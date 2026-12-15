use std::ffi::{c_char, c_int, c_void, CString};
use std::ptr;

const NDI_FOURCC_RGBA: u32 = u32::from_le_bytes(*b"RGBA");
const NDI_FRAME_PROGRESSIVE: c_int = 1;
const NDI_TIMECODE_SYNTHESIZE: i64 = i64::MAX;

#[repr(C)]
struct NdiSendCreate {
    p_ndi_name: *const c_char,
    p_groups: *const c_char,
    clock_video: bool,
    clock_audio: bool,
}

#[repr(C)]
struct NdiVideoFrameV2 {
    xres: c_int,
    yres: c_int,
    fourcc: u32,
    frame_rate_n: c_int,
    frame_rate_d: c_int,
    picture_aspect_ratio: f32,
    frame_format_type: c_int,
    timecode: i64,
    p_data: *mut u8,
    line_stride_in_bytes: c_int,
    p_metadata: *const c_char,
    timestamp: i64,
}

type FnInit = unsafe extern "C" fn() -> bool;
type FnSendCreate = unsafe extern "C" fn(*const NdiSendCreate) -> *mut c_void;
type FnSendDestroy = unsafe extern "C" fn(*mut c_void);
type FnSendVideoV2 = unsafe extern "C" fn(*mut c_void, *const NdiVideoFrameV2);
type FnSendGetConns = unsafe extern "C" fn(*mut c_void, u32) -> c_int;

#[cfg(unix)]
extern "C" {
    fn dlopen(filename: *const c_char, flag: c_int) -> *mut c_void;
    fn dlsym(handle: *mut c_void, symbol: *const c_char) -> *mut c_void;
    fn dlclose(handle: *mut c_void) -> c_int;
}

#[cfg(windows)]
extern "system" {
    fn LoadLibraryA(lp_lib_file_name: *const c_char) -> *mut c_void;
    fn GetProcAddress(h_module: *mut c_void, lp_proc_name: *const c_char) -> *mut c_void;
    fn FreeLibrary(h_lib_module: *mut c_void) -> c_int;
}

unsafe fn open_lib(path: &str) -> *mut c_void {
    let Ok(cpath) = CString::new(path) else { return ptr::null_mut() };
    #[cfg(unix)]
    {
        const RTLD_NOW: c_int = 2;
        dlopen(cpath.as_ptr(), RTLD_NOW)
    }
    #[cfg(windows)]
    {
        LoadLibraryA(cpath.as_ptr())
    }
}

pub(super) unsafe fn load_sym(handle: *mut c_void, name: &str) -> *mut c_void {
    let Ok(cname) = CString::new(name) else { return ptr::null_mut() };
    #[cfg(unix)]
    {
        dlsym(handle, cname.as_ptr())
    }
    #[cfg(windows)]
    {
        GetProcAddress(handle, cname.as_ptr())
    }
}

unsafe fn close_lib(handle: *mut c_void) {
    if handle.is_null() {
        return;
    }
    #[cfg(unix)]
    {
        let _ = dlclose(handle);
    }
    #[cfg(windows)]
    {
        let _ = FreeLibrary(handle);
    }
}

pub struct NdiRuntime {
    handle: *mut c_void,
    pub path: String,
    send_create: FnSendCreate,
    send_destroy: FnSendDestroy,
    send_video_v2: FnSendVideoV2,
    send_get_conns: Option<FnSendGetConns>,
}

unsafe impl Send for NdiRuntime {}
unsafe impl Sync for NdiRuntime {}

impl Drop for NdiRuntime {
    fn drop(&mut self) {
        unsafe { close_lib(self.handle) };
    }
}

impl NdiRuntime {
    pub fn load() -> Result<Self, String> {
        #[cfg(target_os = "macos")]
        let candidates = [
            "/Library/NDI SDK for Apple/lib/macOS/libndi.dylib",
            "/usr/local/lib/libndi.dylib",
            "libndi.dylib",
        ];
        #[cfg(target_os = "windows")]
        let candidates: Vec<String> = {
            let mut list = Vec::new();
            for env_key in ["NDI_RUNTIME_DIR_V6", "NDI_RUNTIME_DIR_V5"] {
                if let Ok(dir) = std::env::var(env_key) {
                    if !dir.trim().is_empty() {
                        list.push(format!(r"{}\Processing.NDI.Lib.x64.dll", dir.trim_end_matches(['\\', '/'])));
                    }
                }
            }
            list.extend([
                "Processing.NDI.Lib.x64.dll".to_string(),
                r"C:\Program Files\NDI\NDI 6 Runtime\v6\Processing.NDI.Lib.x64.dll".to_string(),
                r"C:\Program Files\NDI\NDI 5 Runtime\v5\Processing.NDI.Lib.x64.dll".to_string(),
            ]);
            list
        };
        #[cfg(all(unix, not(target_os = "macos")))]
        let candidates: Vec<String> = {
            let mut list = Vec::new();
            for env_key in ["NDI_RUNTIME_DIR_V6", "NDI_RUNTIME_DIR_V5"] {
                if let Ok(dir) = std::env::var(env_key) {
                    if !dir.trim().is_empty() {
                        list.push(format!("{}/libndi.so", dir.trim_end_matches('/')));
                    }
                }
            }
            list.extend([
                "/usr/local/lib/libndi.so".to_string(),
                "/usr/lib/libndi.so".to_string(),
                "/usr/lib/x86_64-linux-gnu/libndi.so".to_string(),
                "libndi.so".to_string(),
            ]);
            list
        };

        for path in candidates {
            let handle = unsafe { open_lib(&path) };
            if handle.is_null() {
                continue;
            }
            unsafe {
                let p_init = load_sym(handle, "NDIlib_initialize");
                let p_create = load_sym(handle, "NDIlib_send_create");
                let p_destroy = load_sym(handle, "NDIlib_send_destroy");
                let p_send = load_sym(handle, "NDIlib_send_send_video_v2");
                let p_conns = load_sym(handle, "NDIlib_send_get_no_connections");
                if p_init.is_null() || p_create.is_null() || p_destroy.is_null() || p_send.is_null()
                {
                    close_lib(handle);
                    continue;
                }
                let init_fn: FnInit = std::mem::transmute(p_init);
                if !init_fn() {
                    close_lib(handle);
                    return Err("NDIlib_initialize() returned false".into());
                }
                return Ok(Self {
                    handle,
                    path: path.to_string(),
                    send_create: std::mem::transmute(p_create),
                    send_destroy: std::mem::transmute(p_destroy),
                    send_video_v2: std::mem::transmute(p_send),
                    send_get_conns: if p_conns.is_null() {
                        None
                    } else {
                        Some(std::mem::transmute(p_conns))
                    },
                });
            }
        }
        Err("NDI Runtime not found. Install NDI Tools / NDI Runtime to enable NDI output.".into())
    }

    pub(super) fn raw_handle(&self) -> *mut c_void { self.handle }

    pub fn create_sender(&self, name: &str) -> Result<NdiSenderInstance, String> {
        let cname = CString::new(name).map_err(|_| "Invalid NDI stream name".to_string())?;
        let cfg = NdiSendCreate {
            p_ndi_name: cname.as_ptr(),
            p_groups: ptr::null(),
            clock_video: true,
            clock_audio: true,
        };
        let ptr = unsafe { (self.send_create)(&cfg) };
        if ptr.is_null() {
            return Err(format!("Failed to create NDI sender '{name}'"));
        }
        Ok(NdiSenderInstance {
            ptr,
            destroy: self.send_destroy,
            send_video: self.send_video_v2,
            get_conns: self.send_get_conns,
        })
    }
}

pub struct NdiSenderInstance {
    ptr: *mut c_void,
    destroy: FnSendDestroy,
    send_video: FnSendVideoV2,
    get_conns: Option<FnSendGetConns>,
}

unsafe impl Send for NdiSenderInstance {}

impl NdiSenderInstance {
    pub(super) fn raw_ptr(&self) -> usize {
        self.ptr as usize
    }
    pub fn send_rgba(&self, width: u32, height: u32, fps: u8, rgba: &mut [u8]) {
        let expected = (width as usize).saturating_mul(height as usize).saturating_mul(4);
        if rgba.len() < expected || width == 0 || height == 0 {
            return;
        }
        let frame = NdiVideoFrameV2 {
            xres: width as c_int,
            yres: height as c_int,
            fourcc: NDI_FOURCC_RGBA,
            frame_rate_n: i32::from(fps.clamp(15, 60)) * 1000,
            frame_rate_d: 1000,
            picture_aspect_ratio: width as f32 / height as f32,
            frame_format_type: NDI_FRAME_PROGRESSIVE,
            timecode: NDI_TIMECODE_SYNTHESIZE,
            p_data: rgba.as_mut_ptr(),
            line_stride_in_bytes: (width * 4) as c_int,
            p_metadata: ptr::null(),
            timestamp: 0,
        };
        unsafe { (self.send_video)(self.ptr, &frame) };
    }

    pub fn connections(&self) -> usize {
        match self.get_conns {
            Some(f) => unsafe { f(self.ptr, 0).max(0) as usize },
            None => 0,
        }
    }
}

impl Drop for NdiSenderInstance {
    fn drop(&mut self) {
        if !self.ptr.is_null() {
            unsafe { (self.destroy)(self.ptr) };
            self.ptr = ptr::null_mut();
        }
    }
}
