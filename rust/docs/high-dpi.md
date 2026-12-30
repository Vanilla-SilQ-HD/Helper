# Checking window layout on Windows

Run these commands from the `rust` directory.

```sh
cargo test --workspace --locked
cargo clippy --workspace --all-targets --locked -- -D warnings
```

On Windows the placement tests in `tools/app/src/app/placement.rs` check the outer frame, work area, taskbar, secondary monitors with negative origins, detached windows and fractional scaling. The unit tests use synthetic rectangles.

The window manager reports physical pixels. The application measures the border and title bar separately for each window and converts the remaining client area to logical pixels. It uses the tray click position to pick the monitor. When the main panel changes size, only attached windows should follow it. A late resize event from the panel must leave a newly opening window alone until it has a position.

On Linux the preview tests in `tools/app/tests/previews.rs` use the Slint software renderer. They work without a desktop and record control callbacks in memory. To save all preview images with the English and bundled translations, set `PREVIEWS_TO` to an empty directory.

```sh
PREVIEWS_TO=/tmp/ghelper-previews cargo test --locked -p asus-laptop-control --test previews
```

Run `cargo test --locked -p asus-laptop-control --test previews russian_labels_fit` to exercise a live language switch on an emulated 5120 × 1440 display. It checks text measurements and scrolls to the final control on the TUF panel, power page and two classic settings pages. The test switches back to English and checks for unintended control callbacks. The in-memory window adapter applies changes to minimum and maximum size while preserving manual resizing within those limits.

## Manual checks on Windows

Use a test system with the normal app prerequisites. Launching the regular executable can apply saved laptop settings. Close other copies of G-Helper first.

| Scenario | What to check |
| --- | --- |
| Change language while a window is open | Switch from English to Русский in the tray. Check the long profile name, neutral color setting, last button and selected core counts. Restart to check persistence, then select Язык → Как в Windows. Existing entries in the change history keep their original language. |
| 5120 × 1440 at 100%, 125%, 150%, 175%, 200%, 225% and 250% | Open the panel from the tray, open Fans + Power, Settings and All readings, then close and reopen them. Both frames should stay inside the work area. The side window should meet the panel and clear the taskbar. |
| 3840 × 2160 at 150% and 200%, then 1920 × 1080 at 200% and 250% | Check that the columns stack when necessary. Scroll to the bottom of each page. The last controls should be reachable. Switch tabs while scrolled down. |
| Portrait display at 150% and a long translation on a narrow desktop | When the free strip beside the panel is too narrow, check that the second window can attach above or below the panel. With little room in either direction, check both scroll axes and the last power-mode selector. |
| Two displays at different DPI, including one above or to the left | Open the panel from each tray. Drag a side window to the other display. Change the scale, move the taskbar and disconnect the display. The detached window should keep its position when it still fits. |
| Long profile and GPU names, long translated text, light and dark themes | Check that custom modes remain distinguishable, wrapped readings line up and the profile actions leave space for the graph. |
| Japanese and Korean system fonts | Check both CPU and GPU temperature and speed labels. Clicking a speed should switch the units. Clicking the rest of the gauge should open the fan curve. |
| Classic view, devices and dialogs | Check the last key assignment, lighting controls, updates, the color picker and the bottom buttons of a long confirmation. Cancel a color change and check that the original color returns. |

For a quick layout check, set `SLINT_SCALE_FACTOR` for one process only. This scales the Slint content. The native title bar and taskbar still use the desktop DPI. Use real displays with different Windows scale settings to check the full transition.

## Performance

Use the same model data, font, language, monitor and scale for both builds. Compare idle CPU and private memory separately from the time spent updating temperatures. A full `take_snapshot()` includes every pixel in the window. An ordinary sensor update can redraw only the changed area. The test `a_temperature_update_repaints_only_the_top_of_the_panel` checks the dirty region directly without relying on a machine-specific time limit.
