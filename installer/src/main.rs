#![cfg_attr(not(debug_assertions), windows_subsystem = "windows")]

use std::env;
use std::ffi::{c_void, OsStr};
use std::fs;
use std::os::windows::ffi::OsStrExt;
use std::os::windows::process::CommandExt;
use std::path::{Path, PathBuf};
use std::process::Command;

const ONYX_EXE: &[u8] = include_bytes!("../../target/release/onyx.exe");
const WEBVIEW_LOADER: &[u8] = include_bytes!("../../target/release/WebView2Loader.dll");
const APP_ICON: &[u8] = include_bytes!("../../assets/logo.ico");

const APP_NAME: &str = "Onyx";
const APP_TITLE: &str = "Onyx Browser";
const VERSION: &str = "1.0.0";
const PUBLISHER: &str = "Onyx";
const REG_KEY: &str = r"HKCU\Software\Microsoft\Windows\CurrentVersion\Uninstall\Onyx";

#[link(name = "user32")]
extern "system" {
    fn MessageBoxW(
        hwnd: *mut c_void,
        text: *const u16,
        caption: *const u16,
        utype: u32,
    ) -> i32;
}

fn wide(value: &str) -> Vec<u16> {
    OsStr::new(value)
        .encode_wide()
        .chain(std::iter::once(0))
        .collect()
}

fn message(text: &str, caption: &str, utype: u32) -> i32 {
    let text_w = wide(text);
    let caption_w = wide(caption);
    unsafe {
        MessageBoxW(
            std::ptr::null_mut(),
            text_w.as_ptr(),
            caption_w.as_ptr(),
            utype,
        )
    }
}

fn install_dir() -> PathBuf {
    let base = env::var("LOCALAPPDATA").unwrap_or_else(|_| ".".to_string());
    PathBuf::from(base).join("Programs").join(APP_NAME)
}

fn quote(path: &Path) -> String {
    format!("\"{}\"", path.display())
}

fn create_shortcuts(dir: &Path) -> Result<(), String> {
    let exe = dir.join("onyx.exe");
    let icon = dir.join("onyx.ico");
    let uninstall = dir.join("Uninstall.exe");
    let script = format!(
        "$ws = New-Object -ComObject WScript.Shell; \
$desktop = [Environment]::GetFolderPath('Desktop'); \
$programs = [Environment]::GetFolderPath('Programs'); \
$s1 = $ws.CreateShortcut((Join-Path $desktop 'Onyx.lnk')); \
$s1.TargetPath = '{}'; $s1.WorkingDirectory = '{}'; $s1.IconLocation = '{}'; $s1.Description = '{}'; $s1.Save(); \
$s2 = $ws.CreateShortcut((Join-Path $programs 'Onyx.lnk')); \
$s2.TargetPath = '{}'; $s2.WorkingDirectory = '{}'; $s2.IconLocation = '{}'; $s2.Description = '{}'; $s2.Save(); \
$s3 = $ws.CreateShortcut((Join-Path $programs 'Удалить Onyx.lnk')); \
$s3.TargetPath = '{}'; $s3.Arguments = '--uninstall'; $s3.WorkingDirectory = '{}'; $s3.IconLocation = '{}'; $s3.Save();",
        exe.display(),
        dir.display(),
        format!("{},0", icon.display()),
        APP_TITLE,
        exe.display(),
        dir.display(),
        format!("{},0", icon.display()),
        APP_TITLE,
        uninstall.display(),
        dir.display(),
        format!("{},0", icon.display())
    );

    let output = Command::new("powershell")
        .args([
            "-NoProfile",
            "-ExecutionPolicy",
            "Bypass",
            "-WindowStyle",
            "Hidden",
            "-Command",
            &script,
        ])
        .creation_flags(0x0800_0000)
        .output()
        .map_err(|e| e.to_string())?;

    if output.status.success() {
        Ok(())
    } else {
        Err(String::from_utf8_lossy(&output.stderr).trim().to_string())
    }
}

fn reg_add(value_type: &str, name: &str, data: &str) {
    let _ = Command::new("reg")
        .args([
            "add",
            REG_KEY,
            "/v",
            name,
            "/t",
            value_type,
            "/d",
            data,
            "/f",
        ])
        .creation_flags(0x0800_0000)
        .output();
}

fn write_registry(dir: &Path) {
    let exe = dir.join("onyx.exe");
    let icon = dir.join("onyx.ico");
    let uninstall = dir.join("Uninstall.exe");
    reg_add("REG_SZ", "DisplayName", APP_TITLE);
    reg_add("REG_SZ", "DisplayVersion", VERSION);
    reg_add("REG_SZ", "Publisher", PUBLISHER);
    reg_add("REG_SZ", "InstallLocation", &dir.display().to_string());
    reg_add("REG_SZ", "DisplayIcon", &format!("{},0", icon.display()));
    reg_add(
        "REG_SZ",
        "UninstallString",
        &format!("{} --uninstall", quote(&uninstall)),
    );
    reg_add("REG_SZ", "InstallDate", "20260101");
    reg_add("REG_DWORD", "NoModify", "1");
    reg_add("REG_DWORD", "NoRepair", "1");
    reg_add("REG_DWORD", "EstimatedSize", "4096");
    let _ = exe;
}

fn install(dir: &Path) -> Result<(), String> {
    fs::create_dir_all(dir).map_err(|e| e.to_string())?;
    fs::write(dir.join("onyx.exe"), ONYX_EXE).map_err(|e| e.to_string())?;
    fs::write(dir.join("WebView2Loader.dll"), WEBVIEW_LOADER).map_err(|e| e.to_string())?;
    fs::write(dir.join("onyx.ico"), APP_ICON).map_err(|e| e.to_string())?;

    let current = env::current_exe().map_err(|e| e.to_string())?;
    fs::copy(&current, dir.join("Uninstall.exe")).map_err(|e| e.to_string())?;

    create_shortcuts(dir)?;
    write_registry(dir);
    Ok(())
}

fn remove_shortcuts() {
    let script = "$desktop = [Environment]::GetFolderPath('Desktop'); \
$programs = [Environment]::GetFolderPath('Programs'); \
Remove-Item -LiteralPath (Join-Path $desktop 'Onyx.lnk') -Force -ErrorAction SilentlyContinue; \
Remove-Item -LiteralPath (Join-Path $programs 'Onyx.lnk') -Force -ErrorAction SilentlyContinue; \
Remove-Item -LiteralPath (Join-Path $programs 'Удалить Onyx.lnk') -Force -ErrorAction SilentlyContinue;";
    let _ = Command::new("powershell")
        .args([
            "-NoProfile",
            "-ExecutionPolicy",
            "Bypass",
            "-WindowStyle",
            "Hidden",
            "-Command",
            script,
        ])
        .creation_flags(0x0800_0000)
        .output();
}

fn uninstall() {
    let answer = message(
        "Удалить Onyx Browser с этого компьютера?\nПрофиль, кэш и настройки будут удалены.",
        "Удаление Onyx",
        0x0000_0004 | 0x0000_0030 | 0x0001_0000,
    );
    if answer != 6 {
        return;
    }

    let dir = install_dir();
    remove_shortcuts();
    let _ = Command::new("reg")
        .args(["delete", REG_KEY, "/f"])
        .creation_flags(0x0800_0000)
        .output();

    let command = format!(
        "timeout /t 2 /nobreak >nul & rmdir /s /q \"{}\"",
        dir.display()
    );
    let _ = Command::new("cmd")
        .args(["/c", &command])
        .creation_flags(0x0800_0000)
        .spawn();

    message(
        "Onyx Browser удален.",
        "Удаление Onyx",
        0x0000_0040 | 0x0001_0000,
    );
}

fn main() {
    let args: Vec<String> = env::args().collect();
    if args.iter().any(|a| a == "--uninstall") {
        uninstall();
        return;
    }

    let target = install_dir();
    let prompt = format!(
        "Установить Onyx Browser {} в папку:\n{}\n\nЯрлыки будут созданы на Рабочем столе и в меню «Пуск».",
        VERSION,
        target.display()
    );
    let answer = message(
        &prompt,
        "Установка Onyx",
        0x0000_0004 | 0x0000_0020 | 0x0001_0000,
    );
    if answer != 6 {
        return;
    }

    match install(&target) {
        Ok(_) => {
            let exe = target.join("onyx.exe");
            let _ = Command::new(&exe).spawn();
        }
        Err(err) => {
            message(
                &format!("Не удалось установить Onyx Browser.\n\n{}", err),
                "Ошибка установки",
                0x0000_0010 | 0x0001_0000,
            );
        }
    }
}
