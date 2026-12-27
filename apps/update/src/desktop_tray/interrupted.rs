//! A presentation-only icon in the original supervisor's interactive session.
use super::{current_early_attempt, require_visible_station};
use crate::{error, Result};
use std::{
    io,
    path::{Path, PathBuf},
    ptr, thread,
};
use winbridge_protocol::update::DesktopEarlyUpdateAttempt;
use windows_sys::Win32::{
    Foundation::{HWND, LPARAM, LRESULT, WPARAM},
    UI::{
        Shell::{
            DefSubclassProc, RemoveWindowSubclass, SetWindowSubclass, Shell_NotifyIconW, NIF_ICON,
            NIF_MESSAGE, NIF_SHOWTIP, NIF_TIP, NIM_ADD, NIM_DELETE, NIM_SETVERSION, NIN_SELECT,
            NOTIFYICONDATAW, NOTIFYICON_VERSION_4,
        },
        WindowsAndMessaging::{
            CreateWindowExW, DestroyWindow, DispatchMessageW, GetMessageW, LoadIconW, MessageBoxW,
            PostMessageW, SetTimer, IDI_WARNING, MB_ICONWARNING, MB_OK, MB_SETFOREGROUND, MSG,
            WM_APP, WM_TIMER, WS_POPUP,
        },
    },
};

mod details;

const ICON_MESSAGE: u32 = WM_APP + 1;
const SHOW_DETAILS: u32 = WM_APP + 2;
const KEY_SELECT: u32 = NIN_SELECT | 1;

pub(crate) fn notify(directory: PathBuf, attempt: DesktopEarlyUpdateAttempt) {
    if let Err(failure) = thread::Builder::new()
        .name("winbridge-update-warning".into())
        .spawn(move || {
            if let Err(failure) = run(&directory, &attempt) {
                eprintln!("WinBridge interrupted update tray unavailable: {failure}");
            }
        })
    {
        eprintln!("WinBridge interrupted update tray thread unavailable: {failure}");
    }
}

fn wide(value: &str) -> Vec<u16> {
    value.encode_utf16().chain([0]).collect()
}

fn journal_command(runtime: &Path, update_id: &str) -> Result<String> {
    let executable = crate::preparation::tool_path(&runtime.join("winbridge-update.exe"))?;
    Ok(format!(
        "& '{}' journal status {update_id}",
        executable.replace('\'', "''")
    ))
}

fn run(directory: &Path, attempt: &DesktopEarlyUpdateAttempt) -> Result<()> {
    let update = attempt
        .update
        .as_ref()
        .ok_or("Interrupted update ID is required")?;
    let runtime = directory.parent().ok_or("Runtime directory is required")?;
    if !current_early_attempt(directory, attempt)? {
        return Ok(());
    }
    require_visible_station()?;
    let test = runtime
        .file_name()
        .and_then(|name| name.to_str())
        .is_some_and(|name| {
            name.eq_ignore_ascii_case("runtime-test")
                || name.to_ascii_lowercase().starts_with("runtime-test-")
        });
    let title = if test {
        "WinBridge · ТЕСТОВОЕ обновление требует внимания"
    } else {
        "WinBridge · обновление требует внимания"
    };
    let tooltip = format!("{title}\n{}", update.update_id);
    let icon = NoticeIcon::add(&tooltip)?;
    eprintln!(
        "WinBridge Desktop tray {}",
        serde_json::json!({
            "event": "interrupted_update_tray_ready", "updateId": update.update_id,
            "attemptId": attempt.attempt_id, "processId": std::process::id()
        })
    );
    let mut message = MSG::default();
    loop {
        // This dedicated thread owns the hidden window, icon and timer.
        match unsafe { GetMessageW(&mut message, ptr::null_mut(), 0, 0) } {
            -1 => return Err(error(io::Error::last_os_error())),
            0 => return Ok(()),
            _ => {}
        }
        match message.message {
            WM_TIMER if !current_early_attempt(directory, attempt)? => return Ok(()),
            SHOW_DETAILS => {
                if current_early_attempt(directory, attempt)? {
                    let command = journal_command(runtime, &update.update_id)?;
                    let detail = format!(
                        "{}\r\n\r\nID обновления — {}\r\nКлюч запроса — {}",
                        attempt.detail, update.update_id, attempt.key,
                    );
                    // Only a click or keyboard action on the icon opens the dialog.
                    if !details::show(icon.0.hWnd, title, &detail, &command) {
                        eprintln!("WinBridge could not show selectable update details");
                        let fallback = wide(&format!(
                            "{detail}\r\n\r\nДиагностика в PowerShell\r\n{command}\r\n\r\nCtrl+C копирует текст окна."
                        ));
                        if unsafe {
                            MessageBoxW(
                                icon.0.hWnd,
                                fallback.as_ptr(),
                                wide(title).as_ptr(),
                                MB_OK | MB_ICONWARNING | MB_SETFOREGROUND,
                            )
                        } == 0
                        {
                            return Err(error(io::Error::last_os_error()));
                        }
                    }
                }
                return Ok(());
            }
            _ => unsafe {
                DispatchMessageW(&message);
            },
        }
    }
}

unsafe extern "system" fn icon_callback(
    window: HWND,
    message: u32,
    wparam: WPARAM,
    lparam: LPARAM,
    _: usize,
    _: usize,
) -> LRESULT {
    if message == ICON_MESSAGE {
        if matches!((lparam as u32) & 0xffff, NIN_SELECT | KEY_SELECT) {
            // A shell callback can be delivered synchronously. Queue the UI
            // work on our thread and return before opening the details.
            unsafe { PostMessageW(window, SHOW_DETAILS, 0, 0) };
        }
        return 0;
    }
    unsafe { DefSubclassProc(window, message, wparam, lparam) }
}

struct NoticeIcon(NOTIFYICONDATAW);

impl NoticeIcon {
    fn add(tooltip: &str) -> Result<Self> {
        // Use the built-in static class and a shared system warning icon.
        // The window has no visible style and never opens the main Desktop.
        let window = unsafe {
            CreateWindowExW(
                0,
                wide("STATIC").as_ptr(),
                ptr::null(),
                WS_POPUP,
                0,
                0,
                0,
                0,
                ptr::null_mut(),
                ptr::null_mut(),
                ptr::null_mut(),
                ptr::null(),
            )
        };
        if window.is_null() {
            return Err(error(io::Error::last_os_error()));
        }
        let mut tip = [0; 128];
        for (dst, src) in tip[..127].iter_mut().zip(tooltip.encode_utf16()) {
            *dst = src;
        }
        let mut icon = Self(NOTIFYICONDATAW {
            cbSize: std::mem::size_of::<NOTIFYICONDATAW>() as u32,
            hWnd: window,
            uID: 1,
            uFlags: NIF_ICON | NIF_TIP | NIF_SHOWTIP | NIF_MESSAGE,
            uCallbackMessage: ICON_MESSAGE,
            hIcon: unsafe { LoadIconW(ptr::null_mut(), IDI_WARNING) },
            szTip: tip,
            ..Default::default()
        });
        if unsafe { SetWindowSubclass(window, Some(icon_callback), 1, 0) } == 0 {
            return Err("Cannot register the Windows tray message handler".into());
        }
        if icon.0.hIcon.is_null() || unsafe { Shell_NotifyIconW(NIM_ADD, &icon.0) } == 0 {
            return Err("Windows Shell did not add the interrupted update icon".into());
        }
        icon.0.Anonymous.uVersion = NOTIFYICON_VERSION_4;
        if unsafe { Shell_NotifyIconW(NIM_SETVERSION, &icon.0) } == 0 {
            return Err("Windows Shell did not enable tray click and keyboard actions".into());
        }
        if unsafe { SetTimer(window, 1, 3000, None) } == 0 {
            return Err(error(io::Error::last_os_error()));
        }
        Ok(icon)
    }
}

impl Drop for NoticeIcon {
    fn drop(&mut self) {
        unsafe {
            Shell_NotifyIconW(NIM_DELETE, &self.0);
            RemoveWindowSubclass(self.0.hWnd, Some(icon_callback), 1);
            DestroyWindow(self.0.hWnd);
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use windows_sys::Win32::UI::WindowsAndMessaging::{PeekMessageW, SendMessageW, PM_REMOVE};

    #[test]
    fn journal_command_uses_a_quoted_local_path_independent_of_working_directory() {
        let id = "0c313a71-25a1-4c1a-86fc-20fc5691fe7d";
        let original = Path::new(r"\\?\K:\User's projects\WinBridge\runtime");
        assert_eq!(
            journal_command(original, id).unwrap(),
            format!(
                r"& 'K:\User''s projects\WinBridge\runtime\winbridge-update.exe' journal status {id}"
            )
        );
    }

    #[test]
    #[ignore = "Requires the user's interactive Windows Shell"]
    fn interrupted_update_icon_accepts_mouse_and_keyboard_callbacks() {
        require_visible_station().unwrap();
        let icon = NoticeIcon::add("WinBridge · TEST tray callback").unwrap();
        let window = icon.0.hWnd;
        let mut message = MSG::default();
        for action in [NIN_SELECT, KEY_SELECT] {
            // SendMessage bypasses GetMessage and exercises the real handler.
            unsafe { SendMessageW(window, ICON_MESSAGE, 0, action as LPARAM) };
            assert_ne!(
                unsafe {
                    PeekMessageW(&mut message, window, SHOW_DETAILS, SHOW_DETAILS, PM_REMOVE)
                },
                0
            );
        }
    }
}
