use crate::error::{AppError, AppResult};
use crate::ffi::*;
use std::ffi::OsStr;
use std::os::windows::ffi::OsStrExt;

const CF_UNICODETEXT: UINT = 13;
const GMEM_MOVEABLE: UINT = 0x0002;

pub fn set_clipboard_text(text: &str) -> AppResult<()> {
    unsafe {
        if OpenClipboard(0 as HWND) == 0 {
            return Err(AppError::other("OpenClipboard failed"));
        }
        let _ = EmptyClipboard();

        let wide: Vec<u16> = OsStr::new(text).encode_wide().chain(std::iter::once(0)).collect();
        let bytes = wide.len() * std::mem::size_of::<u16>();

        let h_mem = GlobalAlloc(GMEM_MOVEABLE, bytes);
        if h_mem.is_null() {
            CloseClipboard();
            return Err(AppError::other("GlobalAlloc failed"));
        }

        let ptr = GlobalLock(h_mem) as *mut u16;
        if ptr.is_null() {
            GlobalFree(h_mem);
            CloseClipboard();
            return Err(AppError::other("GlobalLock failed"));
        }

        std::ptr::copy_nonoverlapping(wide.as_ptr(), ptr, wide.len());
        GlobalUnlock(h_mem);

        SetClipboardData(CF_UNICODETEXT, h_mem as *mut _);
        CloseClipboard();
        Ok(())
    }
}

