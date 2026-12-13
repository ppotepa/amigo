use windows::Win32::{
    Foundation::*,
    System::{Memory::*, Threading::*},
};

pub struct NativeHandle(pub HANDLE);
impl NativeHandle {
    /// Takes ownership of a handle duplicated into this process by the peer.
    /// # Safety
    ///
    /// `value` must be a valid open kernel handle in this process that nothing else owns or
    /// closes; the returned NativeHandle closes it on drop.
    pub unsafe fn from_raw(value: u64) -> Self {
        Self(HANDLE(value as usize as *mut _))
    }
}
// SAFETY: HANDLE is a pointer-sized kernel object identifier valid process-wide, so moving it
// between threads is sound, and NativeHandle owns it exclusively (no clones), so there is no
// concurrent close.
unsafe impl Send for NativeHandle {}
impl Drop for NativeHandle {
    fn drop(&mut self) {
        // SAFETY: `self.0` is exclusively owned by this NativeHandle (constructor contract),
        // so it is a valid open handle closed exactly once here; the error is ignored because
        // Drop cannot report it.
        unsafe {
            let _ = CloseHandle(self.0);
        }
    }
}

/// Duplicate only into the authenticated peer; the receiving Rust side owns it.
pub fn duplicate_for_process(handle: HANDLE, pid: u32) -> Result<u64, String> {
    // SAFETY: `handle` is a live handle of the current process (caller contract). OpenProcess
    // returns an owned handle that is wrapped in NativeHandle at once and closed on drop;
    // `&mut duplicated` is a valid out pointer; the opened process has PROCESS_DUP_HANDLE,
    // which DuplicateHandle needs on the target; the duplicate is not inheritable.
    unsafe {
        let process =
            NativeHandle(OpenProcess(PROCESS_DUP_HANDLE, false, pid).map_err(|e| e.to_string())?);
        let mut duplicated = HANDLE::default();
        DuplicateHandle(
            GetCurrentProcess(),
            handle,
            process.0,
            &mut duplicated,
            0,
            false,
            DUPLICATE_SAME_ACCESS,
        )
        .map_err(|e| e.to_string())?;
        Ok(duplicated.0 as usize as u64)
    }
}

/// Owns duplicates until a configuration is successfully queued for the peer.
/// Never revoke after transfer: the peer may already have closed/reused them.
pub struct PendingHandles {
    pid: u32,
    handles: Vec<u64>,
}
impl PendingHandles {
    pub fn new(pid: u32) -> Self {
        Self {
            pid,
            handles: Vec::new(),
        }
    }
    pub fn duplicate(&mut self, source: HANDLE) -> Result<u64, String> {
        let handle = duplicate_for_process(source, self.pid)?;
        self.handles.push(handle);
        Ok(handle)
    }
    pub fn transferred(&mut self) {
        self.handles.clear();
    }
}
impl Drop for PendingHandles {
    fn drop(&mut self) {
        if self.handles.is_empty() {
            return;
        }
        // SAFETY: every value in `handles` was produced by DuplicateHandle into process `pid`
        // and never handed over (`transferred` clears the list), so it is a valid handle in
        // that process. DUPLICATE_CLOSE_SOURCE closes the peer copy, and the local copy is
        // wrapped in NativeHandle and closed.
        unsafe {
            let Ok(process) = OpenProcess(PROCESS_DUP_HANDLE, false, self.pid) else {
                return;
            };
            let process = NativeHandle(process);
            for handle in self.handles.drain(..) {
                let mut local = HANDLE::default();
                if DuplicateHandle(
                    process.0,
                    HANDLE(handle as usize as *mut _),
                    GetCurrentProcess(),
                    &mut local,
                    0,
                    false,
                    DUPLICATE_CLOSE_SOURCE | DUPLICATE_SAME_ACCESS,
                )
                .is_ok()
                {
                    drop(NativeHandle(local));
                }
            }
        }
    }
}

pub struct RgbaMapping {
    view: MEMORY_MAPPED_VIEW_ADDRESS,
    length: usize,
    _handle: NativeHandle,
}
// SAFETY: the mapped view is a raw pointer to a file mapping owned exclusively by this struct
// and never aliased by Rust references; the OS mapping is usable from any thread and `_handle`
// is Send.
unsafe impl Send for RgbaMapping {}
impl RgbaMapping {
    /// Takes ownership of a handle duplicated by the authenticated WebView host.
    /// # Safety
    ///
    /// `handle` must be a valid file-mapping handle in this process, duplicated by the
    /// authenticated host, with write access and at least `length` bytes; ownership passes to
    /// the returned mapping.
    pub unsafe fn open(handle: u64, length: usize) -> Result<Self, String> {
        let handle = NativeHandle(HANDLE(handle as usize as *mut _));
        Self::from_handle(handle, length)
    }
    pub fn from_handle(handle: NativeHandle, length: usize) -> Result<Self, String> {
        // SAFETY: `handle.0` is a valid file-mapping handle owned by `handle`, which is stored
        // in `_handle` and so outlives the view; offset 0 and `length` bytes are requested and
        // a null result is rejected right below.
        let view = unsafe { MapViewOfFile(handle.0, FILE_MAP_WRITE, 0, 0, length) };
        if view.Value.is_null() {
            return Err(windows::core::Error::from_thread().to_string());
        }
        Ok(Self {
            view,
            length,
            _handle: handle,
        })
    }
    /// Caller must own the slot until the WebView acknowledges its consumption.
    pub fn write(&mut self, rgba: &[u8]) -> Result<(), String> {
        if rgba.len() != self.length {
            return Err("RGBA mapping size mismatch".into());
        }
        // SAFETY: `self.view.Value` is non-null (checked in from_handle) and maps
        // `self.length` writable bytes (FILE_MAP_WRITE); `rgba.len() == self.length` was
        // checked above; source is a Rust slice and destination an OS mapping, so they cannot
        // overlap; `&mut self` makes this the only writer on our side.
        unsafe {
            std::ptr::copy_nonoverlapping(rgba.as_ptr(), self.view.Value.cast(), rgba.len());
        }
        Ok(())
    }
}
impl Drop for RgbaMapping {
    fn drop(&mut self) {
        // SAFETY: `self.view` came from a successful MapViewOfFile and is unmapped exactly
        // once, here, before `_handle` is closed.
        unsafe {
            let _ = UnmapViewOfFile(self.view);
        }
    }
}
