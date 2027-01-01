use std::sync::mpsc::{self, Receiver};

pub const RELEASE_URL: &str = "https://github.com/fulcain/sdtool-rust/releases/latest";

pub fn start() -> Receiver<Option<String>> {
    let (tx, rx) = mpsc::channel();
    let _ = std::thread::Builder::new()
        .name("sdtool-update-check".to_string())
        .spawn(move || {
            let _ = tx.send(latest_version());
        });
    rx
}

#[cfg(windows)]
fn latest_version() -> Option<String> {
    use std::ffi::c_void;
    use std::ptr;

    type InternetHandle = *mut c_void;

    const WINHTTP_ACCESS_TYPE_AUTOMATIC_PROXY: u32 = 4;
    const WINHTTP_FLAG_SECURE: u32 = 0x0080_0000;
    const MAX_RESPONSE_BYTES: usize = 256 * 1024;

    #[link(name = "winhttp")]
    extern "system" {
        fn WinHttpOpen(
            user_agent: *const u16,
            access_type: u32,
            proxy_name: *const u16,
            proxy_bypass: *const u16,
            flags: u32,
        ) -> InternetHandle;
        fn WinHttpConnect(
            session: InternetHandle,
            server_name: *const u16,
            server_port: u16,
            reserved: u32,
        ) -> InternetHandle;
        fn WinHttpOpenRequest(
            connection: InternetHandle,
            verb: *const u16,
            object_name: *const u16,
            version: *const u16,
            referrer: *const u16,
            accept_types: *const *const u16,
            flags: u32,
        ) -> InternetHandle;
        fn WinHttpSetTimeouts(
            handle: InternetHandle,
            resolve_timeout: i32,
            connect_timeout: i32,
            send_timeout: i32,
            receive_timeout: i32,
        ) -> i32;
        fn WinHttpSendRequest(
            request: InternetHandle,
            headers: *const u16,
            headers_length: u32,
            optional: *mut c_void,
            optional_length: u32,
            total_length: u32,
            context: usize,
        ) -> i32;
        fn WinHttpReceiveResponse(request: InternetHandle, reserved: *mut c_void) -> i32;
        fn WinHttpQueryDataAvailable(request: InternetHandle, bytes_available: *mut u32) -> i32;
        fn WinHttpReadData(
            request: InternetHandle,
            buffer: *mut c_void,
            bytes_to_read: u32,
            bytes_read: *mut u32,
        ) -> i32;
        fn WinHttpCloseHandle(handle: InternetHandle) -> i32;
    }

    struct Handle(InternetHandle);
    impl Drop for Handle {
        fn drop(&mut self) {
            if !self.0.is_null() {
                unsafe { WinHttpCloseHandle(self.0); }
            }
        }
    }

    fn wide(value: &str) -> Vec<u16> {
        value.encode_utf16().chain(std::iter::once(0)).collect()
    }

    let agent = wide(&format!("SDTool/{}", env!("CARGO_PKG_VERSION")));
    let host = wide("api.github.com");
    let path = wide("/repos/fulcain/sdtool-rust/releases/latest");
    let get = wide("GET");
    let headers = wide("Accept: application/vnd.github+json\r\nX-GitHub-Api-Version: 2022-11-28\r\n");
    let accept = wide("application/vnd.github+json");
    let accept_types = [accept.as_ptr(), ptr::null()];

    unsafe {
        let session = Handle(WinHttpOpen(
            agent.as_ptr(), WINHTTP_ACCESS_TYPE_AUTOMATIC_PROXY, ptr::null(), ptr::null(), 0,
        ));
        if session.0.is_null() { return None; }
        if WinHttpSetTimeouts(session.0, 4000, 5000, 5000, 7000) == 0 { return None; }

        let connection = Handle(WinHttpConnect(session.0, host.as_ptr(), 443, 0));
        if connection.0.is_null() { return None; }
        let request = Handle(WinHttpOpenRequest(
            connection.0, get.as_ptr(), path.as_ptr(), ptr::null(), ptr::null(),
            accept_types.as_ptr(), WINHTTP_FLAG_SECURE,
        ));
        if request.0.is_null() { return None; }
        if WinHttpSendRequest(
            request.0, headers.as_ptr(), (headers.len() - 1) as u32,
            ptr::null_mut(), 0, 0, 0,
        ) == 0 || WinHttpReceiveResponse(request.0, ptr::null_mut()) == 0 {
            return None;
        }

        let mut body = Vec::new();
        loop {
            let mut available = 0u32;
            if WinHttpQueryDataAvailable(request.0, &mut available) == 0 || available == 0 {
                break;
            }
            if body.len().saturating_add(available as usize) > MAX_RESPONSE_BYTES {
                return None;
            }
            let mut chunk = vec![0u8; available as usize];
            let mut read = 0u32;
            if WinHttpReadData(request.0, chunk.as_mut_ptr().cast(), available, &mut read) == 0 {
                return None;
            }
            body.extend_from_slice(&chunk[..read.min(available) as usize]);
        }

        let json: serde_json::Value = serde_json::from_slice(&body).ok()?;
        let tag = json.get("tag_name")?.as_str()?;
        let latest = version_tuple(tag)?;
        let installed = version_tuple(env!("CARGO_PKG_VERSION"))?;
        (latest > installed).then(|| tag.trim_start_matches('v').to_string())
    }
}

#[cfg(not(windows))]
fn latest_version() -> Option<String> {
    None
}

fn version_tuple(version: &str) -> Option<(u64, u64, u64)> {
    let mut parts = version.trim_start_matches('v').split('.');
    Some((
        parts.next()?.parse().ok()?,
        parts.next()?.parse().ok()?,
        parts.next()?.parse().ok()?,
    ))
}
