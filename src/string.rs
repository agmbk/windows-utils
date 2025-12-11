/// Converts a string to a UTF-16 encoded, null-terminated `Vec<u16>`.
///
/// # Example
///
/// ```
/// use windows_utils::prelude::PCWSTR;
///
/// let utf16: Vec<u16> = windows_utils::string::to_utf16_with_nul("hello");
///
/// // Null-terminated
/// assert_eq!(utf16.last(), Some(&0));
///
/// // Can be used with FFI APIs that expect null-terminated wide strings.
/// let string: PCWSTR = PCWSTR::from_raw(utf16.as_ptr());
/// ```
pub fn to_utf16_with_nul<S: AsRef<str>>(s: S) -> Vec<u16> {
    s.as_ref().encode_utf16().chain(Some(0)).collect::<Vec<_>>()
}
