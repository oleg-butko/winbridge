//! The supervisor may be the last interactive process. Use standard read-only
//! Windows controls, with no dependency on a running Desktop or WebView.
use super::wide;
use std::ptr;
use windows_sys::Win32::{
    Foundation::{HWND, LPARAM, WPARAM},
    UI::{Controls::EM_SETSEL, WindowsAndMessaging::*},
};

const ERROR_TEXT: i32 = 101;
const COMMAND_TEXT: i32 = 102;
const COPY_ERROR: i32 = 103;
const COPY_COMMAND: i32 = 104;

pub(super) fn show(owner: HWND, title: &str, detail: &str, command: &str) -> bool {
    let layout = template(title, detail, command);
    // The resource is DWORD-aligned and lives through the modal call.
    unsafe {
        DialogBoxIndirectParamW(
            ptr::null_mut(),
            layout.as_ptr().cast(),
            owner,
            Some(callback),
            0,
        ) == IDOK as isize
    }
}

unsafe extern "system" fn callback(dialog: HWND, msg: u32, w: WPARAM, _: LPARAM) -> isize {
    match msg {
        WM_INITDIALOG => 1, // Windows focuses the first selectable field.
        WM_COMMAND if w >> 16 == BN_CLICKED as usize => {
            let field = match w as i32 {
                IDOK | IDCANCEL => {
                    unsafe { EndDialog(dialog, IDOK as isize) };
                    return 1;
                }
                COPY_ERROR => ERROR_TEXT,
                COPY_COMMAND => COMMAND_TEXT,
                _ => return 0,
            };
            // Let EDIT handle Unicode clipboard ownership, just like Ctrl+C.
            unsafe {
                SendDlgItemMessageW(dialog, field, EM_SETSEL, 0, -1);
                SendDlgItemMessageW(dialog, field, WM_COPY, 0, 0);
            }
            1
        }
        _ => 0,
    }
}

// Zero terminates a string and a leading 0xffff denotes a resource ordinal.
// Never let text change the structure of the in-memory template.
fn resource_string(text: &str) -> impl Iterator<Item = u16> + '_ {
    text.encode_utf16()
        .enumerate()
        .map(|(index, unit)| {
            if unit == 0 || (index == 0 && unit == 0xffff) {
                0xfffd
            } else {
                unit
            }
        })
        .chain([0])
}

// Standard DLGTEMPLATE and DLGITEMTEMPLATE records in font-relative dialog
// units. No pointers to application data pass through the message loop.
fn template(title: &str, detail: &str, command: &str) -> Vec<u32> {
    const BUTTON: u16 = 0x80;
    const EDIT: u16 = 0x81;
    const LABEL: u16 = 0x82;
    let edit = WS_TABSTOP
        | WS_BORDER
        | WS_VSCROLL
        | (ES_READONLY | ES_MULTILINE | ES_AUTOVSCROLL | ES_NOHIDESEL) as u32;
    let controls = [
        (
            LABEL,
            -1,
            0,
            [10, 9, 334, 12],
            "WinBridge не подтвердил завершение обновления.",
        ),
        (EDIT, ERROR_TEXT, edit, [10, 23, 334, 84], detail),
        (
            BUTTON,
            COPY_ERROR,
            WS_TABSTOP,
            [10, 111, 116, 16],
            "Копировать ошибку",
        ),
        (
            LABEL,
            -1,
            0,
            [10, 137, 334, 12],
            "Проверить эту попытку в PowerShell",
        ),
        (EDIT, COMMAND_TEXT, edit, [10, 151, 334, 40], command),
        (
            BUTTON,
            COPY_COMMAND,
            WS_TABSTOP,
            [10, 195, 116, 16],
            "Копировать команду",
        ),
        (
            BUTTON,
            IDOK,
            WS_TABSTOP | BS_DEFPUSHBUTTON as u32,
            [272, 195, 72, 16],
            "Закрыть",
        ),
    ];
    let style =
        WS_POPUP | WS_CAPTION | WS_SYSMENU | (DS_CENTER | DS_SETFONT | DS_MODALFRAME) as u32;
    let mut words = vec![
        style as u16,
        (style >> 16) as u16,
        0,
        0,
        controls.len() as u16,
        0,
        0,
        354,
        221,
        0, // no menu
        0, // standard dialog class
    ];
    words.extend(resource_string(title));
    words.push(9);
    words.extend(wide("Segoe UI"));
    for (class, id, flags, bounds, label) in controls {
        if words.len() % 2 != 0 {
            words.push(0);
        }
        let style = WS_CHILD | WS_VISIBLE | flags;
        words.extend([style as u16, (style >> 16) as u16, 0, 0]);
        words.extend(bounds);
        words.extend([id as u16, 0xffff, class]);
        words.extend(resource_string(label));
        words.push(0); // no control creation data
    }
    words.push(0);
    words
        .chunks_exact(2)
        .map(|p| u32::from(p[0]) | (u32::from(p[1]) << 16))
        .collect()
}

#[cfg(test)]
mod tests {
    use super::*;
    use windows_sys::Win32::{
        Foundation::LRESULT,
        UI::{
            Controls::EM_GETSEL,
            Shell::{DefSubclassProc, SetWindowSubclass},
        },
    };

    // Intercept WM_COPY on both controls so the test never touches the user's clipboard.
    unsafe extern "system" fn observe(
        field: HWND,
        msg: u32,
        w: WPARAM,
        l: LPARAM,
        _: usize,
        _: usize,
    ) -> LRESULT {
        if msg == WM_COPY {
            unsafe { SetWindowLongPtrW(field, GWLP_USERDATA, 1) };
            return 0;
        }
        unsafe { DefSubclassProc(field, msg, w, l) }
    }

    #[test]
    fn control_text_cannot_terminate_or_redirect_the_dialog_resource() {
        assert_eq!(
            resource_string("\u{ffff}а\0б").collect::<Vec<_>>(),
            wide("�а�б")
        );
    }

    #[test]
    fn warning_buttons_select_and_copy_only_the_requested_readonly_field() {
        let detail = "Сбой запуска\r\nID обновления — 042ee884";
        let command = "& 'K:\\Каталог A\\winbridge-update.exe' journal status 042ee884";
        let layout = template("WinBridge TEST", detail, command);
        // Create the real dialog without WS_VISIBLE and exercise its native button routing.
        unsafe {
            let dialog = CreateDialogIndirectParamW(
                ptr::null_mut(),
                layout.as_ptr().cast(),
                ptr::null_mut(),
                Some(callback),
                0,
            );
            assert!(!dialog.is_null(), "{}", std::io::Error::last_os_error());
            assert_eq!(IsWindowVisible(dialog), 0);
            for (id, expected) in [(ERROR_TEXT, detail), (COMMAND_TEXT, command)] {
                let field = GetDlgItem(dialog, id);
                assert!(!field.is_null());
                assert_ne!(GetWindowLongW(field, GWL_STYLE) & ES_READONLY, 0);
                let mut buf = [0u16; 512];
                let count = GetDlgItemTextW(dialog, id, buf.as_mut_ptr(), buf.len() as i32);
                assert_eq!(
                    String::from_utf16(&buf[..count as usize]).unwrap(),
                    expected
                );
                assert_ne!(SetWindowSubclass(field, Some(observe), 1, 0), 0);
            }
            for (button, id, other, expected) in [
                (COPY_ERROR, ERROR_TEXT, COMMAND_TEXT, detail),
                (COPY_COMMAND, COMMAND_TEXT, ERROR_TEXT, command),
            ] {
                SendDlgItemMessageW(dialog, button, BM_CLICK, 0, 0);
                let field = GetDlgItem(dialog, id);
                assert_eq!(GetWindowLongPtrW(field, GWLP_USERDATA), 1);
                assert_eq!(
                    GetWindowLongPtrW(GetDlgItem(dialog, other), GWLP_USERDATA),
                    0
                );
                let selection = SendMessageW(field, EM_GETSEL, 0, 0);
                assert_eq!(selection, (expected.encode_utf16().count() as isize) << 16);
                SetWindowLongPtrW(field, GWLP_USERDATA, 0);
            }
            assert_ne!(DestroyWindow(dialog), 0);
        }
    }
}
