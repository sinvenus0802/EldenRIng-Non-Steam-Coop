use std::ffi::c_void;
use std::ffi::OsStr;
use std::os::windows::ffi::OsStrExt;
use std::ptr;

type Handle = *mut c_void;

const INVALID_HANDLE_VALUE: Handle = -1isize as Handle;
const PIPE_ACCESS_DUPLEX: u32 = 0x0000_0003;
const PIPE_TYPE_BYTE: u32 = 0x0000_0000;
const PIPE_READMODE_BYTE: u32 = 0x0000_0000;
const PIPE_WAIT: u32 = 0x0000_0000;
const ERROR_PIPE_CONNECTED: u32 = 535;
const ERROR_BROKEN_PIPE: u32 = 109;

#[link(name = "kernel32")]
extern "system" {
    fn CreateNamedPipeW(
        lp_name: *const u16,
        dw_open_mode: u32,
        dw_pipe_mode: u32,
        n_max_instances: u32,
        n_out_buffer_size: u32,
        n_in_buffer_size: u32,
        n_default_time_out: u32,
        lp_security_attributes: *mut c_void,
    ) -> Handle;
    fn ConnectNamedPipe(h_named_pipe: Handle, lp_overlapped: *mut c_void) -> i32;
    fn DisconnectNamedPipe(h_named_pipe: Handle) -> i32;
    fn ReadFile(
        h_file: Handle,
        lp_buffer: *mut u8,
        n_number_of_bytes_to_read: u32,
        lp_number_of_bytes_read: *mut u32,
        lp_overlapped: *mut c_void,
    ) -> i32;
    fn WriteFile(
        h_file: Handle,
        lp_buffer: *const u8,
        n_number_of_bytes_to_write: u32,
        lp_number_of_bytes_written: *mut u32,
        lp_overlapped: *mut c_void,
    ) -> i32;
    fn CloseHandle(h_object: Handle) -> i32;
    fn GetLastError() -> u32;
}

/// Minimal synchronous Windows named-pipe server handle.
pub struct NamedPipeServer {
    handle: Handle,
}

impl NamedPipeServer {
    pub fn create(pipe_name: &str) -> Result<Self, String> {
        let wide: Vec<u16> = OsStr::new(pipe_name)
            .encode_wide()
            .chain(std::iter::once(0))
            .collect();

        let handle = unsafe {
            CreateNamedPipeW(
                wide.as_ptr(),
                PIPE_ACCESS_DUPLEX,
                PIPE_TYPE_BYTE | PIPE_READMODE_BYTE | PIPE_WAIT,
                64,
                4096,
                4096,
                0,
                ptr::null_mut(),
            )
        };

        if handle == INVALID_HANDLE_VALUE || handle.is_null() {
            let err = unsafe { GetLastError() };
            return Err(format!(
                "CreateNamedPipeW({pipe_name}) failed (Win32 error {err})"
            ));
        }

        Ok(Self { handle })
    }

    /// Block until a client connects to the pipe.
    pub fn accept(&self) -> Result<(), String> {
        let ok = unsafe { ConnectNamedPipe(self.handle, ptr::null_mut()) };
        if ok != 0 {
            return Ok(());
        }
        let err = unsafe { GetLastError() };
        if err == ERROR_PIPE_CONNECTED {
            Ok(())
        } else {
            Err(format!("ConnectNamedPipe failed (Win32 error {err})"))
        }
    }

    pub fn disconnect(&self) {
        unsafe {
            DisconnectNamedPipe(self.handle);
        }
    }

    /// Read available bytes. Returns `Ok(0)` on client disconnect/EOF.
    pub fn read(&self, buf: &mut [u8]) -> Result<usize, String> {
        let mut read_bytes: u32 = 0;
        let ok = unsafe {
            ReadFile(
                self.handle,
                buf.as_mut_ptr(),
                buf.len() as u32,
                &mut read_bytes,
                ptr::null_mut(),
            )
        };
        if ok != 0 {
            Ok(read_bytes as usize)
        } else {
            let err = unsafe { GetLastError() };
            if err == ERROR_BROKEN_PIPE {
                Ok(0)
            } else {
                Err(format!("ReadFile failed (Win32 error {err})"))
            }
        }
    }

    pub fn write_line(&self, line: &str) -> Result<(), String> {
        let data = format!("{line}\n");
        let mut written: u32 = 0;
        let ok = unsafe {
            WriteFile(
                self.handle,
                data.as_ptr(),
                data.len() as u32,
                &mut written,
                ptr::null_mut(),
            )
        };
        if ok != 0 {
            Ok(())
        } else {
            let err = unsafe { GetLastError() };
            Err(format!("WriteFile failed (Win32 error {err})"))
        }
    }
}

impl Drop for NamedPipeServer {
    fn drop(&mut self) {
        if self.handle != INVALID_HANDLE_VALUE && !self.handle.is_null() {
            unsafe {
                CloseHandle(self.handle);
            }
            self.handle = ptr::null_mut();
        }
    }
}
