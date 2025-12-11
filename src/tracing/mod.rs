//! Minimalistic ANSI logging macros with timestamp support.
//!
//! Provides simple `log!`, `info!`, `warn!`, `error!`, and `debug!` macros that
//! print messages with a timestamp and colored log levels.

pub mod ansi;

/// Logs a message with a timestamp and a custom level label.
///
/// Use higher-level macros like `info!`, `warn!`, etc. for convenience.
///
/// # Example
///
/// ```
/// use windows_utils::log;
///
/// log!("INFO", "This is an informational message.");
/// ```
#[macro_export]
macro_rules! log {
    ($level:expr, $($arg:tt)*) => {{
        let now = $crate::time::now();

        ::std::println!(
            "{} {} {}",
            now,
            $level,
            ::std::format_args!($($arg)*)
        );
    }};
}

/// Logs an error message with red `ERROR` label.
///
/// # Example
///
/// ```
/// use windows_utils::error;
///
/// error!("This is an error message: {}", "details");
/// ```
#[macro_export]
macro_rules! error {
    ($($arg:tt)*) => {{
        use $crate::tracing::ansi;

        $crate::log!(::std::format_args!("{}ERROR{}", ansi::RED, ansi::RESET), $($arg)*)
    }};
}

/// Logs an error message with red `ERROR` label.
/// Only active in debug mode, will be compiled out in release builds.
///
/// # Example
///
/// ```
/// use windows_utils::debug_error;
///
/// debug_error!("This is a debug error message: {}", "details");
/// ```
#[macro_export]
macro_rules! debug_error {
    ($($arg:tt)*) => {
        #[cfg(debug_assertions)]
        $crate::error!($($arg)*)
    }
}

/// Logs a warning message with yellow `WARN` label.
///
/// # Example
///
/// ```
/// use windows_utils::warn;
///
/// warn!("This is a warning message: {}", "details");
/// ```
#[macro_export]
macro_rules! warn {
    ($($arg:tt)*) => {{
        use $crate::tracing::ansi;

        $crate::log!(::std::format_args!("{}WARN{}", ansi::YELLOW, ansi::RESET), $($arg)*)
    }};
}

/// Logs a warning message with yellow `WARN` label.
/// Only active in debug mode, will be compiled out in release builds.
///
/// # Example
///
/// ```
/// use windows_utils::debug_warn;
///
/// debug_warn!("This is a debug warning message: {}", "details");
/// ```
#[macro_export]
macro_rules! debug_warn {
    ($($arg:tt)*) => {
        #[cfg(debug_assertions)]
        $crate::warn!($($arg)*)
    }
}

/// Logs an informational message with green `INFO` label.
///
/// # Example
///
/// ```
/// use windows_utils::info;
///
/// info!("This is an informational message: {}", "details");
/// ```
#[macro_export]
macro_rules! info {
    ($($arg:tt)*) => {{
        use $crate::tracing::ansi;

        $crate::log!(::std::format_args!("{}INFO{}", ansi::GREEN, ansi::RESET), $($arg)*)
    }};
}

/// Logs an informational message with green `INFO` label.
/// Only active in debug mode, will be compiled out in release builds.
///
/// # Example
///
/// ```
/// use windows_utils::debug_info;
///
/// debug_info!("This is a debug informational message: {}", "details");
/// ```
#[macro_export]
macro_rules! debug_info {
    ($($arg:tt)*) => {
        #[cfg(debug_assertions)]
        $crate::info!($($arg)*)
    }
}

/// Logs a debug message with cyan `DEBUG` label.
/// Only active in debug mode, will be compiled out in release builds.
///
/// # Example
///
/// ```
/// use windows_utils::debug;
///
/// debug!("This is a debug message: {}", "details");
/// ```
#[macro_export]
macro_rules! debug {
    ($($arg:tt)*) => {
        #[cfg(debug_assertions)]
        {
            use $crate::tracing::ansi;

            $crate::log!(::std::format_args!("{}DEBUG{}", ansi::CYAN, ansi::RESET), $($arg)*)
        }
    };
}
