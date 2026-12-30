//! 更新本程序，照源码的 `AutoUpdateControl`：打开主窗口时查询 GitHub 的最新发布，12 小时最多一次；
//! 有新版本时先问，选“否”之后不再为同一版本询问。
//! 源码下载 zip 再由 PowerShell 覆盖；这里只有一个文件，正在运行的程序可以改名，所以直接替换。

use crate::updates::{download, download_optional};
use asus_planner::updates::{HELPER_REPOSITORY, Release, newer_release};
use std::io::{ErrorKind, Write};
use std::path::{Path, PathBuf};
use std::sync::OnceLock;
use std::time::Duration;
use windows_sys::Win32::Security::Cryptography::{BCRYPT_SHA256_ALG_HANDLE, BCryptHash};

pub const VERSION: &str = env!("CARGO_PKG_VERSION");
pub const INTERVAL: Duration = Duration::from_secs(12 * 60 * 60);
/// 以管理员身份重新启动后直接更新，不再询问。与源码的参数相同。
pub const FORCED: &str = "autoupdate";
/// 更新完成后启动新版本时带的参数。
const UPDATED: &str = "--updated";

static RESTART: OnceLock<PathBuf> = OnceLock::new();

pub enum Outcome {
    /// 文件已经替换，本程序退出后启动新版本。
    Replaced,
    /// 已经以管理员身份启动另一份来更新。
    Elevated,
    /// 用户没有同意管理员权限。
    Declined,
}

pub fn releases() -> String {
    format!("https://github.com/{HELPER_REPOSITORY}/releases")
}

pub fn check() -> Result<Option<Release>, String> {
    let path = format!("/repos/{HELPER_REPOSITORY}/releases/latest");
    let Some(body) = download_optional("api.github.com", &path)? else {
        // GitHub returns 404 until the first stable release is published.
        return Ok(None);
    };
    let json = String::from_utf8(body).map_err(|error| error.to_string())?;
    newer_release(&json, VERSION)
}

fn verify(bytes: &[u8], release: &Release) -> Result<(), String> {
    if bytes.len() as u64 != release.size || !bytes.starts_with(b"MZ") {
        return Err(format!("invalid executable, {} bytes", bytes.len()));
    }
    let size = u32::try_from(bytes.len()).map_err(|_| "update too large")?;
    let mut digest = [0u8; 32];
    // BCryptHash consumes the input synchronously and writes one SHA-256 digest.
    let status = unsafe {
        BCryptHash(
            BCRYPT_SHA256_ALG_HANDLE,
            std::ptr::null(),
            0,
            bytes.as_ptr(),
            size,
            digest.as_mut_ptr(),
            digest.len() as u32,
        )
    };
    if status < 0 {
        return Err(format!("BCryptHash failed: {status:#x}"));
    }
    if digest != release.sha256 {
        return Err("Helper.exe SHA-256 mismatch".into());
    }
    Ok(())
}

/// 由前一份程序启动，要等它退出。
pub fn follows_another(argument: Option<&str>) -> bool {
    matches!(argument, Some(FORCED | UPDATED)) || argument.is_some_and(crate::elevate::relaunched)
}

pub fn install(release: &Release, administrator: bool) -> Result<Outcome, String> {
    let program = std::env::current_exe().map_err(|error| error.to_string())?;
    let new = program.with_extension(format!("{}.new", std::process::id()));
    let mut file = match std::fs::File::create_new(&new) {
        Ok(file) => file,
        Err(error) if error.kind() == ErrorKind::PermissionDenied && !administrator => {
            return Ok(match crate::elevate::start(FORCED) {
                Ok(()) => Outcome::Elevated,
                Err(_) => Outcome::Declined,
            });
        }
        Err(error) => return Err(format!("{}: {error}", new.display())),
    };
    let result = download("github.com", &release.path()).and_then(|bytes| {
        verify(&bytes, release)?;
        file.write_all(&bytes)
            .and_then(|()| file.sync_all())
            .map_err(|e| e.to_string())
    });
    drop(file);
    let result = result.and_then(|()| replace(&program, &new).map_err(|e| e.to_string()));
    if let Err(error) = result {
        let _ = std::fs::remove_file(&new);
        return Err(error);
    }
    let _ = RESTART.set(program);
    Ok(Outcome::Replaced)
}

/// 换上新文件；换不上时恢复原来的。
fn replace(program: &Path, new: &Path) -> std::io::Result<()> {
    let old = program.with_extension("exe.old");
    std::fs::rename(program, &old)?;
    std::fs::rename(new, program).inspect_err(|_| {
        let _ = std::fs::rename(&old, program);
    })
}

/// 退出前最后一步：启动换好的新版本。
pub fn restart() -> std::io::Result<()> {
    match RESTART.get() {
        Some(program) => std::process::Command::new(program)
            .arg(UPDATED)
            .spawn()
            .map(drop)
            .inspect_err(|_| {
                let _ = std::fs::rename(program.with_extension("exe.old"), program);
            }),
        None => Ok(()),
    }
}

/// 新版本已经运行，删除换下来的旧文件。
pub fn clean_up(argument: Option<&str>) {
    if argument == Some(UPDATED) {
        std::thread::spawn(|| {
            // 前一份程序可能还在退出。
            std::thread::sleep(Duration::from_secs(3));
            if let Ok(program) = std::env::current_exe() {
                let _ = std::fs::remove_file(program.with_extension("exe.old"));
            }
        });
    }
}

#[cfg(test)]
mod tests {
    use super::{Release, replace, verify};

    #[test]
    fn checks_the_download_before_replacing_helper() {
        let release = Release {
            version: "0.296.10".into(),
            size: 8,
            sha256: [
                0x97, 0x2b, 0x8e, 0xff, 0x29, 0x6c, 0x09, 0x11, 0x75, 0x0f, 0x09, 0x9d, 0x01, 0x70,
                0x2f, 0xae, 0x6e, 0x38, 0x5c, 0x77, 0x8c, 0x96, 0x19, 0xed, 0x16, 0xb5, 0x7e, 0x51,
                0xfe, 0x3c, 0xa6, 0x5e,
            ],
        };
        assert_eq!(verify(b"MZHelper", &release), Ok(()));
        assert!(
            verify(b"MZHacker", &release)
                .unwrap_err()
                .contains("SHA-256")
        );
        assert!(verify(b"MZ", &release).is_err());
        assert!(verify(b"noHelper", &release).is_err());
    }

    #[test]
    fn replaces_the_file_or_restores_it() {
        let folder = std::env::temp_dir().join(format!("self-update-{}", std::process::id()));
        std::fs::create_dir_all(&folder).unwrap();
        let (program, new) = (folder.join("app.exe"), folder.join("app.new"));
        std::fs::write(&program, "1").unwrap();
        assert!(replace(&program, &new).is_err());
        assert_eq!(std::fs::read_to_string(&program).unwrap(), "1");
        std::fs::write(&new, "2").unwrap();
        replace(&program, &new).unwrap();
        assert_eq!(std::fs::read_to_string(&program).unwrap(), "2");
        assert_eq!(
            std::fs::read_to_string(folder.join("app.exe.old")).unwrap(),
            "1"
        );
        std::fs::remove_dir_all(&folder).unwrap();
    }
}
