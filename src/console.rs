use windows::Win32::System::Console::{
    AllocConsole, CONSOLE_MODE, GetConsoleMode, GetStdHandle, STD_OUTPUT_HANDLE, SetConsoleCP,
    SetConsoleMode, SetConsoleOutputCP, SetConsoleTitleW,
};
use windows::core::{Error, PCWSTR};

use crate::string::to_utf16_with_nul;

pub(crate) mod prelude {
    pub use windows::Win32::System::Console::{
        CONSOLE_MODE, DISABLE_NEWLINE_AUTO_RETURN, ENABLE_AUTO_POSITION, ENABLE_ECHO_INPUT,
        ENABLE_EXTENDED_FLAGS, ENABLE_INSERT_MODE, ENABLE_LINE_INPUT, ENABLE_LVB_GRID_WORLDWIDE,
        ENABLE_MOUSE_INPUT, ENABLE_PROCESSED_INPUT, ENABLE_PROCESSED_OUTPUT,
        ENABLE_QUICK_EDIT_MODE, ENABLE_VIRTUAL_TERMINAL_INPUT, ENABLE_VIRTUAL_TERMINAL_PROCESSING,
        ENABLE_WINDOW_INPUT, ENABLE_WRAP_AT_EOL_OUTPUT,
    };
}

/// Allocates a new console for the calling process
pub fn attach_console(title: &str, mode: CONSOLE_MODE) -> Result<(), Error> {
    // https://learn.microsoft.com/en-us/windows/console/allocconsole
    unsafe {
        // Fails if a console is already attached
        let _ = AllocConsole();

        SetConsoleOutputCP(65001)?;
        SetConsoleCP(65001)?;
    };

    // https://learn.microsoft.com/en-us/windows/console/setconsoletitle
    unsafe { SetConsoleTitleW(PCWSTR(to_utf16_with_nul(title).as_ptr())) }?;

    // https://learn.microsoft.com/en-us/windows/console/getstdhandle
    let stdout = unsafe { GetStdHandle(STD_OUTPUT_HANDLE) }?;

    if mode.0 != 0 {
        let mut current_mode: CONSOLE_MODE = CONSOLE_MODE::default();
        // https://learn.microsoft.com/en-us/windows/console/getconsolemode
        unsafe { GetConsoleMode(stdout, &raw mut current_mode) }?;

        // https://learn.microsoft.com/en-us/windows/console/setconsolemode
        unsafe { SetConsoleMode(stdout, current_mode | mode) }?;
    }

    Ok(())
}
