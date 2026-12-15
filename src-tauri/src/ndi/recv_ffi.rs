use std::ffi::{c_char, c_int, c_void, CStr, CString};
use std::ptr;

use super::ffi::{load_sym, NdiRuntime};

pub const NDI_RECV_COLOR_BGRX_BGRA: c_int = 0;
pub const NDI_RECV_BANDWIDTH_HIGHEST: c_int = 100;
pub const NDI_FRAME_TYPE_VIDEO: c_int = 1;

#[repr(C)]
pub struct NdiSourceRaw {
    pub p_ndi_name: *const c_char,
    pub p_url_address: *const c_char,
}

#[repr(C)]
struct NdiFindCreate {
    show_local_sources: bool,
    p_groups: *const c_char,
    p_extra_ips: *const c_char,
}

#[repr(C)]
struct NdiRecvCreateV3 {
    source_to_connect_to: NdiSourceRaw,
    color_format: c_int,
    bandwidth: c_int,
    allow_video_fields: bool,
    p_ndi_recv_name: *const c_char,
}

#[repr(C)]
pub struct NdiVideoFrameRecvV2 {
    pub xres: c_int,
    pub yres: c_int,
    pub fourcc: u32,
    pub frame_rate_n: c_int,
    pub frame_rate_d: c_int,
    pub picture_aspect_ratio: f32,
    pub frame_format_type: c_int,
    pub timecode: i64,
    pub p_data: *mut u8,
    pub line_stride_in_bytes: c_int,
    pub p_metadata: *const c_char,
    pub timestamp: i64,
}

#[repr(C)]
pub struct NdiAudioFrameRecvV2 {
    pub sample_rate: c_int,
    pub no_channels: c_int,
    pub no_samples: c_int,
    pub timecode: i64,
    pub p_data: *mut f32,
    pub channel_stride_in_bytes: c_int,
    pub p_metadata: *const c_char,
    pub timestamp: i64,
}

#[repr(C)]
pub struct NdiMetadataFrame {
    pub length: c_int,
    pub timecode: i64,
    pub p_data: *mut c_char,
}

type FnFindCreateV2 = unsafe extern "C" fn(*const NdiFindCreate) -> *mut c_void;
type FnFindDestroy = unsafe extern "C" fn(*mut c_void);
type FnFindWait = unsafe extern "C" fn(*mut c_void, u32) -> bool;
type FnFindGetSources = unsafe extern "C" fn(*mut c_void, *mut u32) -> *const NdiSourceRaw;
type FnRecvCreateV3 = unsafe extern "C" fn(*const NdiRecvCreateV3) -> *mut c_void;
type FnRecvDestroy = unsafe extern "C" fn(*mut c_void);
type FnRecvConnect = unsafe extern "C" fn(*mut c_void, *const NdiSourceRaw);
type FnRecvCaptureV2 = unsafe extern "C" fn(*mut c_void, *mut NdiVideoFrameRecvV2, *mut NdiAudioFrameRecvV2, *mut NdiMetadataFrame, u32) -> c_int;
type FnRecvFreeVideoV2 = unsafe extern "C" fn(*mut c_void, *const NdiVideoFrameRecvV2);

pub struct NdiRecvSymbols {
    find_create: FnFindCreateV2,
    find_destroy: FnFindDestroy,
    find_wait: FnFindWait,
    find_get_sources: FnFindGetSources,
    recv_create: FnRecvCreateV3,
    recv_destroy: FnRecvDestroy,
    recv_connect: FnRecvConnect,
    recv_capture: FnRecvCaptureV2,
    recv_free_video: FnRecvFreeVideoV2,
}

impl NdiRecvSymbols {
    pub fn load(rt: &NdiRuntime) -> Result<Self, String> {
        let h = rt.raw_handle();
        unsafe {
            let fc = load_sym(h, "NDIlib_find_create_v2");
            let fd = load_sym(h, "NDIlib_find_destroy");
            let fw = load_sym(h, "NDIlib_find_wait_for_sources");
            let fg = load_sym(h, "NDIlib_find_get_current_sources");
            let rc = load_sym(h, "NDIlib_recv_create_v3");
            let rd = load_sym(h, "NDIlib_recv_destroy");
            let rn = load_sym(h, "NDIlib_recv_connect");
            let rx = load_sym(h, "NDIlib_recv_capture_v2");
            let rf = load_sym(h, "NDIlib_recv_free_video_v2");
            if [fc, fd, fw, fg, rc, rd, rn, rx, rf].iter().any(|p| p.is_null()) {
                return Err("NDI Receiver symbols not available in runtime".into());
            }
            Ok(Self {
                find_create: std::mem::transmute(fc),
                find_destroy: std::mem::transmute(fd),
                find_wait: std::mem::transmute(fw),
                find_get_sources: std::mem::transmute(fg),
                recv_create: std::mem::transmute(rc),
                recv_destroy: std::mem::transmute(rd),
                recv_connect: std::mem::transmute(rn),
                recv_capture: std::mem::transmute(rx),
                recv_free_video: std::mem::transmute(rf),
            })
        }
    }

    pub fn find_sources(&self, wait_ms: u32) -> Result<Vec<(String, String)>, String> {
        let cfg = NdiFindCreate { show_local_sources: true, p_groups: ptr::null(), p_extra_ips: ptr::null() };
        let finder = unsafe { (self.find_create)(&cfg) };
        if finder.is_null() {
            return Err("Failed creating NDI finder".into());
        }
        unsafe { (self.find_wait)(finder, wait_ms) };
        let mut count = 0u32;
        let ptr = unsafe { (self.find_get_sources)(finder, &mut count) };
        let mut out = Vec::new();
        if !ptr.is_null() && count > 0 {
            let slice = unsafe { std::slice::from_raw_parts(ptr, count as usize) };
            for s in slice {
                let name = if s.p_ndi_name.is_null() { String::new() } else { unsafe { CStr::from_ptr(s.p_ndi_name) }.to_string_lossy().to_string() };
                let url = if s.p_url_address.is_null() { String::new() } else { unsafe { CStr::from_ptr(s.p_url_address) }.to_string_lossy().to_string() };
                if !name.is_empty() {
                    out.push((name, url));
                }
            }
        }
        unsafe { (self.find_destroy)(finder) };
        Ok(out)
    }

    pub fn create_receiver(&self, source_name: &str) -> Result<NdiReceiverHandle<'_>, String> {
        let cname = CString::new(source_name).map_err(|_| "Invalid NDI source name".to_string())?;
        let rname = CString::new("Lumina Live Receiver").unwrap();
        let src = NdiSourceRaw { p_ndi_name: cname.as_ptr(), p_url_address: ptr::null() };
        let cfg = NdiRecvCreateV3 {
            source_to_connect_to: src,
            color_format: NDI_RECV_COLOR_BGRX_BGRA,
            bandwidth: NDI_RECV_BANDWIDTH_HIGHEST,
            allow_video_fields: false,
            p_ndi_recv_name: rname.as_ptr(),
        };
        let ptr = unsafe { (self.recv_create)(&cfg) };
        if ptr.is_null() {
            return Err("Failed creating NDI receiver".into());
        }
        let conn_src = NdiSourceRaw { p_ndi_name: cname.as_ptr(), p_url_address: ptr::null() };
        unsafe { (self.recv_connect)(ptr, &conn_src) };
        Ok(NdiReceiverHandle { ptr, syms: self })
    }
}

pub struct NdiReceiverHandle<'a> {
    ptr: *mut c_void,
    syms: &'a NdiRecvSymbols,
}

impl<'a> NdiReceiverHandle<'a> {
    pub fn capture_video(&self, timeout_ms: u32) -> Option<NdiVideoFrameRecvV2> {
        let mut vf: NdiVideoFrameRecvV2 = unsafe { std::mem::zeroed() };
        let kind = unsafe { (self.syms.recv_capture)(self.ptr, &mut vf, ptr::null_mut(), ptr::null_mut(), timeout_ms) };
        if kind == NDI_FRAME_TYPE_VIDEO && !vf.p_data.is_null() && vf.xres > 0 && vf.yres > 0 {
            Some(vf)
        } else {
            None
        }
    }

    pub fn free_video(&self, vf: &NdiVideoFrameRecvV2) {
        unsafe { (self.syms.recv_free_video)(self.ptr, vf) };
    }
}

impl Drop for NdiReceiverHandle<'_> {
    fn drop(&mut self) {
        if !self.ptr.is_null() {
            unsafe { (self.syms.recv_destroy)(self.ptr) };
            self.ptr = ptr::null_mut();
        }
    }
}
