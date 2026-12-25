use std::{os::windows::process::CommandExt, path::Path, ptr::null_mut};
use videohaler::storage::{FINAL, validate, wide};
use windows_sys::Win32::{
    Foundation::{CloseHandle, ERROR_ALREADY_EXISTS, GetLastError, HANDLE, RECT},
    Graphics::Gdi::{MONITOR_DEFAULTTONULL, MonitorFromRect},
    System::Threading::{CREATE_NO_WINDOW, CreateMutexW},
    UI::{Shell::ShellExecuteW, WindowsAndMessaging::*},
};
pub struct Instance(HANDLE);
impl Drop for Instance {
    fn drop(&mut self) {
        unsafe {
            CloseHandle(self.0);
        }
    }
}
pub fn instance() -> Option<Instance> {
    unsafe {
        let mutex = CreateMutexW(
            null_mut(),
            0,
            wide(Path::new(concat!("Local\\", env!("PRODUCT")))).as_ptr(),
        );
        let err = GetLastError();
        if mutex.is_null() {
            return None;
        }
        let guard = Instance(mutex);
        if err == ERROR_ALREADY_EXISTS {
            let hwnd = FindWindowW(null_mut(), wide(Path::new(env!("PRODUCT"))).as_ptr());
            if !hwnd.is_null() {
                if IsIconic(hwnd) != 0 {
                    ShowWindow(hwnd, SW_RESTORE);
                }
                SetForegroundWindow(hwnd);
            }
            return None;
        }
        Some(guard)
    }
}
pub fn valid_window(v: &[f32; 4]) -> bool {
    let [x, y, w, h] = *v;
    if !(480.0..=5000.0).contains(&w)
        || !(360.0..=3200.0).contains(&h)
        || x.abs() > 32000.0
        || y.abs() > 32000.0
    {
        return false;
    }
    let r = RECT {
        left: x as i32,
        top: y as i32,
        right: (x + 180.0) as i32,
        bottom: (y + 24.0) as i32,
    };
    unsafe { !MonitorFromRect(&r, MONITOR_DEFAULTTONULL).is_null() }
}
pub fn open(path: &Path, is_dir: bool, select: bool) -> Result<(), String> {
    let err = videohaler::i18n::tr(
        "This file or folder is no longer available.",
        "Dit bestand of deze map is niet meer beschikbaar.",
    );
    if !path.is_absolute() {
        return Err(err.into());
    }
    if is_dir {
        if !path.is_dir() {
            return Err(err.into());
        }
    } else {
        validate(path.parent().ok_or(err)?, path).map_err(|_| err)?;
        if !FINAL.contains(
            &path
                .extension()
                .and_then(|s| s.to_str())
                .unwrap_or_default(),
        ) {
            return Err(err.into());
        }
    }
    if select {
        let exe = std::path::PathBuf::from(std::env::var_os("SystemRoot").ok_or(err)?)
            .join("explorer.exe");
        std::process::Command::new(exe)
            .arg("/select,")
            .arg(path)
            .creation_flags(CREATE_NO_WINDOW)
            .spawn()
            .map_err(|_| err)?;
    } else {
        let action = wide(Path::new("open"));
        if (unsafe {
            ShellExecuteW(
                null_mut(),
                action.as_ptr(),
                wide(path).as_ptr(),
                null_mut(),
                null_mut(),
                SW_SHOWNORMAL,
            )
        } as isize)
            <= 32
        {
            return Err(videohaler::i18n::tr(
                "Could not open the file. Check your default app in Windows.",
                "Openen is mislukt. Controleer de standaardapp in Windows.",
            )
            .into());
        }
    }
    Ok(())
}
