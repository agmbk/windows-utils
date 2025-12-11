use std::fs::File;
use std::io::Write;
use std::sync::Arc;
use std::sync::atomic::{AtomicBool, Ordering};
use std::thread;
use std::thread::JoinHandle;

use windows::Win32::Foundation::HANDLE;
use windows::Win32::Storage::FileSystem::{ReadFile, WriteFile};
use windows::Win32::System::Console::{GetStdHandle, STD_HANDLE, SetStdHandle};
use windows::Win32::System::Pipes::CreatePipe;
use windows::core::{Error, Free};

pub(crate) mod prelude {
    pub use windows::Win32::System::Console::{
        STD_ERROR_HANDLE, STD_HANDLE, STD_INPUT_HANDLE, STD_OUTPUT_HANDLE,
    };
}

/// Pipes standard io to a file
pub fn pipe_std_to_file(
    handle: STD_HANDLE,
    mut file: File,
    exit: Arc<AtomicBool>,
) -> JoinHandle<Result<(), Error>> {
    thread::spawn(move || unsafe {
        let mut read_pipe: HANDLE = HANDLE::default();
        let mut write_pipe: HANDLE = HANDLE::default();

        // https://learn.microsoft.com/en-us/windows/win32/api/namedpipeapi/nf-namedpipeapi-createpipe
        CreatePipe(&raw mut read_pipe, &raw mut write_pipe, None, 0)?;

        // https://learn.microsoft.com/en-us/windows/console/getstdhandle
        let original_handle = GetStdHandle(handle)?;
        // https://learn.microsoft.com/en-us/windows/console/setstdhandle
        SetStdHandle(handle, write_pipe)?;

        let mut buffer = [0u8; 8 * 1024];
        loop {
            let mut bytes_read: u32 = 0;

            // https://learn.microsoft.com/en-us/windows/win32/api/fileapi/nf-fileapi-readfile
            ReadFile(
                read_pipe,
                Some(&mut buffer),
                Some(&raw mut bytes_read),
                None,
            )?;

            if bytes_read == 0 {
                break;
            }

            let read = &buffer[..bytes_read as usize];

            // https://learn.microsoft.com/en-us/windows/win32/api/fileapi/nf-fileapi-writefile
            WriteFile(original_handle, Some(read), None, None)?;

            if exit.load(Ordering::Acquire) {
                break;
            }

            if let Err(err) = file.write_all(read) {
                eprintln!("Failed to write: {err:?}");
                break;
            }
            let _ = file.flush();
        }

        // https://learn.microsoft.com/en-us/windows/console/setstdhandle
        SetStdHandle(handle, original_handle)?;
        write_pipe.free();
        read_pipe.free();

        Ok(())
    })
}
