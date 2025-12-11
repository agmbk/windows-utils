use windows::Win32::System::SystemInformation::GetLocalTime;

/// Returns the current local time formatted as `YYYY-MM-DD HH:MM:SS`.
#[must_use]
pub fn now() -> String {
    unsafe {
        // https://learn.microsoft.com/en-us/windows/win32/api/sysinfoapi/nf-sysinfoapi-getlocaltime
        let time = GetLocalTime();

        format!(
            "{:04}-{:02}-{:02} {:02}:{:02}:{:02}.{:03}",
            time.wYear,
            time.wMonth,
            time.wDay,
            time.wHour,
            time.wMinute,
            time.wSecond,
            time.wMilliseconds
        )
    }
}
