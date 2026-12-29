//! Windows 返回的是虚拟桌面上的物理坐标。只在把客户区的上限交给 Slint 时换算一次。

use super::{App, HANDHELD, handle};
use crate::overlay::screen_info;
use asus_planner::interface;
use slint::winit_030::{EventResult, WinitWindowAccessor, winit::event::WindowEvent};
use slint::{ComponentHandle, Global, PhysicalPosition};
use std::sync::atomic::Ordering;
use std::time::Duration;
use windows_sys::Win32::Foundation::{HWND, POINT, RECT};
use windows_sys::Win32::Graphics::Gdi::{
    HMONITOR, MONITOR_DEFAULTTONEAREST, MonitorFromPoint, MonitorFromRect, MonitorFromWindow,
};
use windows_sys::Win32::UI::HiDpi::{GetDpiForMonitor, MDT_EFFECTIVE_DPI};
use windows_sys::Win32::UI::WindowsAndMessaging::{
    GetClientRect, GetCursorPos, GetWindowRect, IsIconic,
};

#[derive(Clone, Copy)]
pub(super) enum Place {
    Centre,
    /// 记住打开托盘时的鼠标位置，不能等窗口建好才取。
    Corner(POINT),
    /// 主窗口内容变化，仍靠所在屏幕的角落。
    Resized,
    Beside(RECT),
    /// 保留用户拖到的位置，只把越界的部分移回来。
    Current,
}

impl Place {
    pub(super) fn corner() -> Self {
        let mut cursor = POINT::default();
        unsafe { GetCursorPos(&mut cursor) };
        Self::Corner(cursor)
    }

    pub(super) fn beside(window: &slint::Window) -> Self {
        handle(window)
            .and_then(frame)
            .map_or(Self::Centre, Self::Beside)
    }

    fn touches(self, side: RECT) -> bool {
        let Self::Beside(main) = self else {
            return false;
        };
        ((side.right == main.left || side.left == main.right)
            && side.top < main.bottom
            && side.bottom > main.top)
            || ((side.bottom == main.top || side.top == main.bottom)
                && side.left < main.right
                && side.right > main.left)
    }

    fn area(self, hwnd: Option<HWND>, scale: f32) -> Option<Area> {
        let monitor = unsafe {
            match self {
                Self::Corner(point) => MonitorFromPoint(point, MONITOR_DEFAULTTONEAREST),
                Self::Beside(rect) => MonitorFromRect(&rect, MONITOR_DEFAULTTONEAREST),
                _ => MonitorFromWindow(hwnd?, MONITOR_DEFAULTTONEAREST),
            }
        };
        let info = screen_info(monitor)?.monitorInfo;
        Some(Area {
            screen: info.rcMonitor,
            work: info.rcWork,
            scale: if hwnd.is_none() {
                initial_scale(monitor, scale)
            } else {
                scale
            },
        })
    }
}

// 窗口还没显示时，Slint 可能仍在用上一次显示时的屏幕比例。
fn initial_scale(monitor: HMONITOR, fallback: f32) -> f32 {
    if let Some(scale) = std::env::var("SLINT_SCALE_FACTOR")
        .ok()
        .and_then(|value| value.parse::<f32>().ok())
        .filter(|value| value.is_finite() && *value > 0.0)
    {
        return scale;
    }
    let (mut x, mut y) = (0, 0);
    if unsafe { GetDpiForMonitor(monitor, MDT_EFFECTIVE_DPI, &mut x, &mut y) } == 0 && x > 0 {
        x as f32 / 96.0
    } else {
        fallback
    }
}

fn frame(hwnd: HWND) -> Option<RECT> {
    let mut rect = RECT::default();
    (unsafe { GetWindowRect(hwnd, &mut rect) } != 0).then_some(rect)
}

fn border(hwnd: HWND, outer: RECT) -> Option<(i32, i32)> {
    let mut client = RECT::default();
    if unsafe { IsIconic(hwnd) != 0 || GetClientRect(hwnd, &mut client) == 0 } {
        return None;
    }
    Some((
        outer.right - outer.left - client.right,
        outer.bottom - outer.top - client.bottom,
    ))
}

struct Area {
    screen: RECT,
    work: RECT,
    scale: f32,
}

enum Dock {
    Left,
    Right,
    Above,
    Below,
}

impl Area {
    fn gap(&self) -> i32 {
        (10.0 * self.scale).round() as i32
    }

    fn min_room(&self) -> i32 {
        (240.0 * self.scale).ceil() as i32
    }

    // 首次布局时 Slint 会把不足最小尺寸的客户区再扩一格逻辑像素。
    // 例如 539 × 175% = 943.25，首帧实际使用 540 × 175% = 945 像素。
    fn initial_pixels(&self, value: f32, reflow: bool) -> i32 {
        let units = value.round();
        let minimum = f64::from(units) * f64::from(self.scale);
        let pixels = (value * self.scale).round();
        if reflow && minimum.round() < minimum && pixels == minimum.round() as f32 {
            ((units + 1.) * self.scale).round() as i32
        } else {
            pixels as i32
        }
    }

    // 竖屏上优先利用主窗口上方或下方的空间，避免把旁边的窗口挤成窄条。
    // 初次显示时边框尚未确定，选边只依赖主窗口和工作区。
    fn dock(&self, main: RECT) -> (Dock, i32) {
        let area = self.work;
        let left = main.left - area.left - self.gap();
        let right = area.right - main.right - self.gap();
        let above = main.top - area.top - self.gap();
        let below = area.bottom - main.bottom - self.gap();
        let horizontal = left.max(right);
        let vertical = above.max(below);
        if ((horizontal as f32) < 356.0 * self.scale && vertical as f32 >= 340.0 * self.scale)
            || (horizontal < self.min_room() && vertical >= self.min_room())
        {
            if above >= below {
                (Dock::Above, above)
            } else {
                (Dock::Below, below)
            }
        } else if left >= right {
            (Dock::Left, left)
        } else {
            (Dock::Right, right)
        }
    }

    fn limits(&self, place: Place, border: (i32, i32)) -> (f32, f32) {
        let gap = self.gap();
        let area = self.work;
        let mut width = area.right - area.left - 2 * gap;
        let mut height = area.bottom - area.top - 2 * gap;
        // 在较长的一边给子窗口留出可以操作的空间。主面板只有放不下才滚动。
        if matches!(place, Place::Corner(_) | Place::Resized)
            && width.max(height) - self.min_room() >= (340.0 * self.scale).ceil() as i32
        {
            if height > width {
                height -= self.min_room();
            } else {
                width -= self.min_room();
            }
        }
        if let Place::Beside(main) = place {
            match self.dock(main) {
                (Dock::Above | Dock::Below, room) => height = height.min(room),
                // 长译文使主窗口更宽时，允许横向滚动，至少留出能操作的宽度。
                (_, room) if room >= self.min_room() => width = width.min(room),
                _ => {}
            }
        }
        let logical = |v: i32| {
            let units = (v as f32 / self.scale).floor().max(1.0);
            let pixels = f64::from(units) * f64::from(self.scale);
            // Slint 会把低于最小尺寸的客户区再扩一格。向下舍入时让上限也落在
            // 实际像素内，避免 f32 转回 f64 后仅因尾数误差再多占一个逻辑像素。
            if pixels.round() < pixels {
                (pixels.floor() as f32 / self.scale).next_down().max(1.0)
            } else {
                units
            }
        };
        (logical(width - border.0), logical(height - border.1))
    }

    // Windows 可能要到下一帧才缩小客户区。先按上限定位，避免窗口贴边后再跳一次。
    fn constrained(&self, mut rect: RECT, limits: (f32, f32), border: (i32, i32)) -> RECT {
        let pixels = |logical: f32| (logical * self.scale).round() as i32;
        rect.right = rect.right.min(rect.left + pixels(limits.0) + border.0);
        rect.bottom = rect.bottom.min(rect.top + pixels(limits.1) + border.1);
        rect
    }

    fn origin(&self, place: Place, frame: RECT, handheld: bool) -> PhysicalPosition {
        let area = self.work;
        let gap = self.gap();
        let (width, height) = (frame.right - frame.left, frame.bottom - frame.top);
        let right = area.right - width;
        let bottom = area.bottom - height;
        let (x, y) = match place {
            Place::Corner(_) | Place::Resized if handheld => {
                let screen = self.screen;
                (
                    right - gap,
                    screen.top + interface::ally_top(screen.bottom - screen.top, height),
                )
            }
            Place::Corner(_) | Place::Resized => {
                let top = area.top > self.screen.top;
                (right - gap, if top { area.top + gap } else { bottom - gap })
            }
            Place::Beside(main) => match self.dock(main).0 {
                Dock::Above => (main.right - width, main.top - height),
                Dock::Below => (main.right - width, main.bottom),
                dock => {
                    let x = if matches!(dock, Dock::Left) {
                        main.left - width
                    } else {
                        main.right
                    };
                    let y = if area.top > self.screen.top {
                        main.top
                    } else {
                        main.bottom - height
                    };
                    (x, y)
                }
            },
            Place::Centre => ((area.left + right) / 2, (area.top + bottom) / 2),
            Place::Current => (frame.left, frame.top),
        };
        PhysicalPosition::new(
            x.clamp(area.left, right.max(area.left)),
            y.clamp(area.top, bottom.max(area.top)),
        )
    }
}

fn apply_limits(app: App<'_>, (width, height): (f32, f32)) -> bool {
    if (app.get_work_width(), app.get_work_height()) == (width, height) {
        return false;
    }
    app.set_work_width(width);
    app.set_work_height(height);
    true
}

/// 先按目标屏幕限制首次显示的尺寸，创建窗口后再扣除实际边框和标题栏。
pub(super) fn prepare<W: ComponentHandle>(component: &W, place: Place)
where
    for<'a> App<'a>: Global<'a, W>,
{
    if let Some(area) = place.area(None, component.window().scale_factor()) {
        let window = component.window();
        let hwnd = handle(window);
        let insets = hwnd
            .and_then(|hwnd| border(hwnd, frame(hwnd)?))
            .unwrap_or_default();
        let limits = area.limits(place, insets);
        let changed = apply_limits(component.global::<App>(), limits);
        // 在 winit 创建或显示原生窗口之前就给出目标位置。隐藏时的尺寸可能来自另一个 DPI。
        let size = window.size().to_logical(window.scale_factor());
        if size.width > 0. && size.height > 0. {
            let reflow = changed || hwnd.is_none();
            let outer = RECT {
                right: area.initial_pixels(size.width, reflow) + insets.0,
                bottom: area.initial_pixels(size.height, reflow) + insets.1,
                ..RECT::default()
            };
            let target = area.constrained(outer, limits, insets);
            let pos = area.origin(place, target, HANDHELD.load(Ordering::Acquire));
            if window.position() != pos {
                window.set_position(pos);
            }
        }
    }
}

pub(super) fn fit<W: ComponentHandle + 'static>(component: &W, place: Place, repeat: bool)
where
    for<'a> App<'a>: Global<'a, W>,
{
    let window = component.window();
    if !window.is_visible() {
        return;
    }
    let Some(hwnd) = handle(window) else {
        // 事件循环尚未启动时，show() 已完成布局，但原生窗口仍未建立。
        prepare(component, place);
        return;
    };
    let Some(outer) = frame(hwnd) else { return };
    let Some(border) = border(hwnd, outer) else {
        return;
    };
    let Some(area) = place.area(Some(hwnd), window.scale_factor()) else {
        return;
    };
    let limits = area.limits(place, border);
    let app = component.global::<App>();
    // 异步回调可能在窗口已经换屏或重新贴边后到达，不再应用旧的尺寸限制。
    if !repeat && (app.get_work_width(), app.get_work_height()) != limits {
        return;
    }
    let changed = apply_limits(app, limits);
    // 布局稳定后按实际边框贴齐。分数缩放下 Windows 可能将宽度向上取整。
    let target = if changed {
        area.constrained(outer, limits, border)
    } else {
        outer
    };
    let pos = area.origin(place, target, HANDHELD.load(Ordering::Acquire));
    if (outer.left, outer.top) != (pos.x, pos.y) {
        window.set_position(pos);
    }
    // 主面板由 Resized 事件连同子窗口一起定位，不能在此单独移动而丢失上下贴边关系。
    if changed && repeat && !matches!(place, Place::Resized | Place::Corner(_)) {
        let weak = component.as_weak();
        slint::Timer::single_shot(Duration::from_millis(16), move || {
            if let Some(component) = weak.upgrade() {
                fit(&component, place, false);
            }
        });
    }
}

pub(super) fn refresh<W: ComponentHandle + 'static>(component: Option<&W>, place: Place)
where
    for<'a> App<'a>: Global<'a, W>,
{
    if let Some(component) = component {
        fit(component, place, true);
    }
}

// 主窗口的延迟缩放事件不能把正在打开的子窗口当成用户拖走的窗口。
// 屏幕或工作区变化时，才需要检查已分离的子窗口有没有越界。
fn side_target(
    previous: Place,
    current: Place,
    side: RECT,
    include_detached: bool,
) -> Option<Place> {
    if previous.touches(side) || current.touches(side) {
        Some(current)
    } else {
        include_detached.then_some(Place::Current)
    }
}

pub(super) fn refresh_side<W: ComponentHandle + 'static>(
    component: Option<&W>,
    previous: Place,
    current: Place,
    include_detached: bool,
) where
    for<'a> App<'a>: Global<'a, W>,
{
    if let Some(component) = component.filter(|c| c.window().is_visible())
        && let Some(rect) = handle(component.window()).and_then(frame)
        && let Some(place) = side_target(previous, current, rect, include_detached)
    {
        fit(component, place, true);
    }
}

/// 拖到相同 DPI 的另一台显示器也要重新取工作区。让 winit 先处理 DPI 变化。
pub(super) fn watch(window: &slint::Window, main: bool, refit: impl Fn() + Clone + 'static) {
    let mut last_monitor = None;
    let timer = slint::Timer::default();
    window.on_winit_window_event(move |window, event| {
        let changed = match event {
            WindowEvent::ScaleFactorChanged { .. } => true,
            // Slint 的尺寸变化通知早于原生窗口真正应用尺寸的时刻。
            WindowEvent::Resized(_) => main,
            WindowEvent::Moved(_) => handle(window).is_some_and(|hwnd| {
                let monitor = unsafe { MonitorFromWindow(hwnd, MONITOR_DEFAULTTONEAREST) };
                last_monitor
                    .replace(monitor)
                    .is_some_and(|old| old != monitor)
            }),
            _ => false,
        };
        if changed {
            timer.start(
                slint::TimerMode::SingleShot,
                Duration::from_millis(16),
                refit.clone(),
            );
        }
        EventResult::Propagate
    });
}

#[cfg(test)]
mod tests {
    use super::*;

    fn rect(left: i32, top: i32, width: i32, height: i32) -> RECT {
        RECT {
            left,
            top,
            right: left + width,
            bottom: top + height,
        }
    }

    #[test]
    fn fits_the_client_and_the_whole_frame_at_fractional_dpi() {
        for (w, h) in [
            (5120, 1440),
            (3840, 2160),
            (2560, 1440),
            (1920, 1080),
            (1366, 768),
        ] {
            for scale in [1.0, 1.25, 1.5, 1.75, 2.0, 2.25, 2.5] {
                let area = Area {
                    screen: rect(0, 0, w, h),
                    work: rect(0, 0, w, h - 58),
                    scale,
                };
                let (width, height) = area.limits(Place::Current, (17, 47));
                let frame = rect(
                    0,
                    0,
                    (width * scale).round() as i32 + 17,
                    (height * scale).round() as i32 + 47,
                );
                let point = area.origin(Place::Resized, frame, false);
                assert!(point.x >= area.gap() && point.y >= area.gap());
                assert_eq!(point.x + frame.right, area.work.right - area.gap());
                assert_eq!(point.y + frame.bottom, area.work.bottom - area.gap());
                assert!(point.x - area.gap() < scale.ceil() as i32);
                assert!(point.y - area.gap() < scale.ceil() as i32);
            }
        }
    }

    #[test]
    fn first_frame_matches_slints_minimum_without_rounding_again_on_reshow() {
        let area = Area {
            screen: rect(0, 0, 5120, 1440),
            work: rect(0, 0, 5120, 1382),
            scale: 1.75,
        };
        assert_eq!(area.initial_pixels(539., true), 945);
        assert_eq!(area.initial_pixels(540., true), 945);
        assert_eq!(area.initial_pixels(945. / area.scale, false), 945);
        assert_eq!(area.initial_pixels(943. / area.scale, false), 943);
        assert_eq!(area.initial_pixels(384., true), 672);
    }

    #[test]
    fn wide_translations_leave_room_for_the_other_window_in_both_orientations() {
        for (width, height, scale) in [(1920, 1000, 3.), (1080, 1870, 2.5), (1366, 720, 2.)] {
            let work = rect(0, 0, width, height);
            let area = Area {
                screen: work,
                work,
                scale,
            };
            let px = |value: f32| (value * scale).round() as i32;
            let corner = Place::Corner(POINT::default());
            let limits = area.limits(corner, (0, 0));
            assert_eq!(limits, area.limits(Place::Resized, (0, 0)));
            let panel = area.constrained(rect(0, 0, px(462.), px(539.)), limits, (0, 0));
            let pos = area.origin(corner, panel, false);
            let main = rect(pos.x, pos.y, panel.right, panel.bottom);
            let beside = Place::Beside(main);
            assert!(area.dock(main).1 >= area.min_room());
            let border = (px(16.), px(39.));
            let frame = area.constrained(
                rect(0, 0, px(690.) + border.0, px(560.) + border.1),
                area.limits(beside, border),
                border,
            );
            let pos = area.origin(beside, frame, false);
            assert!(pos.x >= area.gap() && pos.y >= area.gap());
            assert!(beside.touches(rect(pos.x, pos.y, frame.right, frame.bottom)));
        }
    }

    #[test]
    fn narrow_client_limits_do_not_round_up_to_an_extra_logical_pixel() {
        // 屏幕宽度、缩放、实际客户区宽度。后两例回转为 f64 时会比整像素略大。
        for (width, scale, client) in [
            (1920, 1.75, 1195),
            (1920, 2.25, 992),
            (1150, 1.75, 425),
            (2081, 2.25, 1154),
        ] {
            let area = Area {
                screen: rect(0, 0, width, 1080),
                work: rect(0, 0, width, 1000),
                scale,
            };
            let panel = (384.0_f32 * scale).round() as i32;
            let left = width - area.gap() - panel;
            let beside = Place::Beside(rect(left, 40, panel, 900));
            let (limit, _) = area.limits(beside, (16, 39));
            let physical = f64::from(limit) * f64::from(scale);
            assert!(physical <= f64::from(client));
            assert_eq!(physical.round() as i32, client);
            let point = area.origin(beside, rect(0, 0, client + 16, 900), false);
            assert_eq!(point.x + client + 16, left);
            assert!(point.x >= area.gap());
        }
    }

    #[test]
    fn scaled_title_bars_fit_with_the_panel_at_ultrawide_resolutions() {
        for scale in [1.0, 1.25, 1.5, 1.75, 2.0, 2.25, 2.5, 3.0, 4.0] {
            let area = Area {
                screen: rect(-5120, -180, 5120, 1440),
                work: rect(-5120, -180, 5120, 1440 - (48.0_f32 * scale).round() as i32),
                scale,
            };
            let px = |value: f32| (value * scale).round() as i32;
            let panel = area.constrained(
                rect(0, 0, px(384.), px(539.)),
                area.limits(Place::Resized, (0, 0)),
                (0, 0),
            );
            let pos = area.origin(Place::Resized, panel, false);
            let main = rect(pos.x, pos.y, panel.right, panel.bottom);
            for border in [(0, 0), (16, 39), (px(16.), px(39.))] {
                let beside = Place::Beside(main);
                let limits = area.limits(beside, border);
                let frame = area.constrained(
                    rect(0, 0, px(690.) + border.0, px(610.) + border.1),
                    limits,
                    border,
                );
                let p = area.origin(beside, frame, false);
                assert!(p.y >= area.work.top + area.gap());
                assert!(p.x >= area.work.left + area.gap());
                assert_eq!(p.x + frame.right, main.left);
                assert_eq!(p.y + frame.bottom, area.work.bottom - area.gap());
                assert!(frame.bottom > border.1);
            }
        }
    }

    #[test]
    fn first_frame_and_reshow_share_the_same_corner_at_250_percent() {
        let area = Area {
            screen: rect(0, 0, 5120, 1440),
            work: rect(0, 0, 5120, 1382),
            scale: 2.5,
        };
        let corner = Place::Corner(POINT::default());
        let panel = area.constrained(
            rect(104, 104, 960, 1348),
            area.limits(corner, (0, 0)),
            (0, 0),
        );
        let first = area.origin(corner, panel, false);
        assert_eq!(first, PhysicalPosition::new(4135, 27));
        let main = rect(first.x, first.y, 960, 1330);
        assert_eq!(area.origin(Place::Resized, main, false), first);
        let side = Place::Beside(main);
        let frame = (16, 39);
        let child = area.constrained(rect(52, 52, 1741, 1439), area.limits(side, frame), frame);
        assert_eq!(
            area.origin(side, child, false),
            PhysicalPosition::new(2394, 25)
        );
    }

    #[test]
    fn taskbar_is_relative_to_the_monitor_not_the_primary_origin() {
        let mut area = Area {
            screen: rect(-1920, 320, 1920, 1080),
            work: rect(-1920, 320, 1920, 1020),
            scale: 1.5,
        };
        let panel = rect(0, 0, 576, 750);
        assert_eq!(
            area.origin(Place::Resized, panel, false),
            PhysicalPosition::new(-591, 575)
        );
        area.screen = rect(-1920, -1080, 1920, 1080);
        area.work = rect(-1920, -1020, 1920, 1020);
        assert_eq!(
            area.origin(Place::Resized, panel, false),
            PhysicalPosition::new(-591, -1005)
        );
        assert_eq!(
            area.origin(Place::Corner(POINT::default()), panel, true),
            PhysicalPosition::new(-591, -860)
        );
    }

    #[test]
    fn side_window_uses_the_free_side_and_does_not_cover_the_panel() {
        let area = Area {
            screen: rect(0, 0, 1920, 1080),
            work: rect(0, 0, 1920, 1000),
            scale: 2.0,
        };
        let main = rect(1132, 20, 768, 960);
        let place = Place::Beside(main);
        assert!(place.touches(rect(20, 20, 1112, 960)));
        assert!(!place.touches(rect(20, 20, 840, 620)));
        assert!(!place.touches(rect(20, -900, 1112, 880)));
        assert_eq!(area.limits(place, (16, 60)), (548.0, 450.0));
        let child = rect(0, 0, 1112, 960);
        assert_eq!(
            area.origin(place, child, false),
            PhysicalPosition::new(20, 20)
        );
        let left = rect(20, 20, 768, 960);
        assert!(Place::Beside(left).touches(rect(788, 20, 1112, 960)));
        assert_eq!(
            area.origin(Place::Beside(left), child, false),
            PhysicalPosition::new(788, 20)
        );
        let area = Area { scale: 2.5, ..area };
        let narrow = Place::Beside(rect(935, 25, 960, 950));
        assert_eq!(area.limits(narrow, (16, 39)), (357., 364.));
        let translated = Place::Beside(rect(740, 25, 1155, 950));
        assert_eq!(area.limits(translated, (16, 39)), (279., 364.));
        let side = rect(0, 0, 714, 949);
        assert_eq!(
            area.origin(translated, side, false),
            PhysicalPosition::new(26, 26)
        );
    }

    #[test]
    fn a_late_panel_resize_cannot_expand_a_side_window_while_it_opens() {
        let panel = Place::Beside(rect(935, 25, 960, 950));
        let opening = rect(156, 156, 926, 989);
        assert!(side_target(panel, panel, opening, false).is_none());
        assert!(matches!(
            side_target(panel, panel, opening, true),
            Some(Place::Current)
        ));

        let attached = rect(26, 26, 909, 949);
        let moved = Place::Beside(rect(1575, 25, 960, 1300));
        let Some(Place::Beside(target)) = side_target(panel, moved, attached, false) else {
            panic!("an attached window must follow the panel");
        };
        assert_eq!(target.left, 1575);
    }

    #[test]
    fn portrait_monitor_uses_the_free_space_above_or_below_the_panel() {
        let mut area = Area {
            screen: rect(0, 0, 1080, 1920),
            work: rect(0, 0, 1080, 1870),
            scale: 1.5,
        };
        let above = Place::Beside(rect(489, 1046, 576, 809));
        assert_eq!(area.limits(above, (16, 39)), (689., 661.));
        let detail = rect(0, 0, 1050, 954);
        assert_eq!(
            area.origin(above, detail, false),
            PhysicalPosition::new(15, 92)
        );
        assert!(above.touches(rect(15, 92, 1050, 954)));
        assert!(!above.touches(rect(15, 92, 350, 954)));

        area.work = rect(0, 50, 1080, 1870);
        let below = Place::Beside(rect(489, 65, 576, 809));
        assert_eq!(area.limits(below, (16, 39)), (689., 661.));
        assert_eq!(
            area.origin(below, detail, false),
            PhysicalPosition::new(15, 874)
        );
        assert!(below.touches(rect(15, 874, 1050, 954)));
    }

    #[test]
    fn disconnect_and_resize_keep_a_dragged_window_in_bounds() {
        let area = Area {
            screen: rect(0, 0, 1920, 1080),
            work: rect(60, 0, 1860, 1080),
            scale: 1.25,
        };
        for (x, y, expected) in [
            (340, 123, (340, 123)),
            (-2200, -360, (60, 0)),
            (3100, 1400, (1020, 320)),
        ] {
            let point = area.origin(Place::Current, rect(x, y, 900, 760), false);
            assert_eq!((point.x, point.y), expected);
        }
        let large = rect(-1, -1, 2300, 1440);
        assert_eq!(
            area.origin(Place::Current, large, false),
            PhysicalPosition::new(60, 0)
        );
    }
}
