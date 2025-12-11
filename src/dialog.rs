use windows::Win32::UI::Controls::{
    TASKDIALOG_COMMON_BUTTON_FLAGS, TD_ERROR_ICON, TD_INFORMATION_ICON, TD_SHIELD_ICON,
    TD_WARNING_ICON, TaskDialog,
};
use windows::Win32::UI::WindowsAndMessaging::MESSAGEBOX_RESULT;
use windows::core::{Error, PCWSTR};

use crate::string::to_utf16_with_nul;

pub(crate) mod prelude {
    pub use windows::Win32::UI::Controls::{
        TASKDIALOG_COMMON_BUTTON_FLAGS, TDCBF_ABORT_BUTTON, TDCBF_CANCEL_BUTTON,
        TDCBF_CLOSE_BUTTON, TDCBF_CONTINUE_BUTTON, TDCBF_HELP_BUTTON, TDCBF_IGNORE_BUTTON,
        TDCBF_NO_BUTTON, TDCBF_OK_BUTTON, TDCBF_RETRY_BUTTON, TDCBF_TRYAGAIN_BUTTON,
        TDCBF_YES_BUTTON,
    };
    pub use windows::Win32::UI::WindowsAndMessaging::{
        IDABORT, IDASYNC, IDCANCEL, IDCLOSE, IDCONTINUE, IDHELP, IDIGNORE, IDNO, IDOK, IDRETRY,
        IDTIMEOUT, IDTRYAGAIN, IDYES, MESSAGEBOX_RESULT,
    };
}

/// Display a task dialog.
///
/// # Parameters
///
/// * `title` - The title bar text.
/// * `main` - The main instruction.
/// * `content` - Supporting text or instructions.
/// * `button` - Common button flags (e.g. [`TDCBF_OK_BUTTON`]).
/// * `icon` - An icon such as [`TD_INFORMATION_ICON`].
///
/// # Errors
///
/// * `S_OK` - The operation completed successfully.
/// * `E_OUTOFMEMORY` - There is insufficient memory to complete the operation.
/// * `E_INVALIDARG` - One or more arguments are not valid.
/// * `E_FAIL` - The operation failed.
pub fn dialog(
    title: &str,
    main: &str,
    content: &str,
    button: TASKDIALOG_COMMON_BUTTON_FLAGS,
    icon: PCWSTR,
) -> Result<MESSAGEBOX_RESULT, Error> {
    unsafe {
        let title = to_utf16_with_nul(title);
        let main = to_utf16_with_nul(main);
        let content = to_utf16_with_nul(content);
        let mut result = MESSAGEBOX_RESULT::default();

        // https://learn.microsoft.com/en-us/windows/win32/api/commctrl/nf-commctrl-taskdialog
        TaskDialog(
            None,
            None,
            PCWSTR(title.as_ptr()),
            PCWSTR(main.as_ptr()),
            PCWSTR(content.as_ptr()),
            button,
            icon,
            Some(&raw mut result.0),
        )
        .map(|()| result)
    }
}

/// Show a shield dialog with a "Yes" button.
///
/// # Errors
///
/// - `S_OK`: The operation completed successfully.
/// - `E_OUTOFMEMORY`: There is insufficient memory to complete the operation.
/// - `E_INVALIDARG`: One or more arguments are not valid.
/// - `E_FAIL`: The operation failed.
pub fn shield_dialog(
    title: &str,
    main: &str,
    content: &str,
    button: TASKDIALOG_COMMON_BUTTON_FLAGS,
) -> Result<MESSAGEBOX_RESULT, Error> {
    dialog(title, main, content, button, TD_SHIELD_ICON)
}

/// Show an error dialog with a "Cancel" button.
///
/// # Errors
///
/// - `S_OK`: The operation completed successfully.
/// - `E_OUTOFMEMORY`: There is insufficient memory to complete the operation.
/// - `E_INVALIDARG`: One or more arguments are not valid.
/// - `E_FAIL`: The operation failed.
pub fn error_dialog(
    title: &str,
    main: &str,
    content: &str,
    button: TASKDIALOG_COMMON_BUTTON_FLAGS,
) -> Result<MESSAGEBOX_RESULT, Error> {
    dialog(title, main, content, button, TD_ERROR_ICON)
}

/// Show a warning dialog with a "Continue" button.
///
/// # Errors
///
/// - `S_OK`: The operation completed successfully.
/// - `E_OUTOFMEMORY`: There is insufficient memory to complete the operation.
/// - `E_INVALIDARG`: One or more arguments are not valid.
/// - `E_FAIL`: The operation failed.
pub fn warn_dialog(
    title: &str,
    main: &str,
    content: &str,
    button: TASKDIALOG_COMMON_BUTTON_FLAGS,
) -> Result<MESSAGEBOX_RESULT, Error> {
    dialog(title, main, content, button, TD_WARNING_ICON)
}

/// Show an info dialog with an "OK" button.
///
/// # Errors
///
/// - `S_OK`: The operation completed successfully.
/// - `E_OUTOFMEMORY`: There is insufficient memory to complete the operation.
/// - `E_INVALIDARG`: One or more arguments are not valid.
/// - `E_FAIL`: The operation failed.
pub fn info_dialog(
    title: &str,
    main: &str,
    content: &str,
    button: TASKDIALOG_COMMON_BUTTON_FLAGS,
) -> Result<MESSAGEBOX_RESULT, Error> {
    dialog(title, main, content, button, TD_INFORMATION_ICON)
}
