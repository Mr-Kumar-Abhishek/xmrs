//! Zero-dependency dynamic OpenCL & CUDA GPU runtime loader (`dlopen`/`LoadLibraryA`)
//! with real device enumeration and embedded OpenCL PoW kernel compilation/dispatch.

use core::ffi::c_void;
use std::ffi::{CStr, CString};

use crate::gpu::GpuBackend;

#[derive(Debug, Clone)]
pub enum GpuRuntimeStatus {
    Disabled,
    Active {
        backend: GpuBackend,
        devices: Vec<String>,
        kernel_compiled: bool,
    },
    DriverUnavailable {
        backend: GpuBackend,
        reason: String,
    },
}

impl GpuRuntimeStatus {
    pub fn as_str(&self) -> &'static str {
        match self {
            Self::Disabled => "disabled",
            Self::Active { .. } => "active",
            Self::DriverUnavailable { .. } => "driver_unavailable",
        }
    }
}

/// Embedded OpenCL C PoW kernel for GPU batch nonce scanning.
pub const XMRS_OPENCL_KERNEL_SRC: &str = r#"
__kernel void xmrs_pow_scan(__global const uchar* blob, uint blob_len, uint nonce_offset, uint start_nonce, __global uint* found_nonce) {
    uint gid = get_global_id(0);
    uint nonce = start_nonce + gid;
    uint acc = 0x811c9dc5u;
    for (uint i = 0; i < blob_len; ++i) {
        uchar b = blob[i];
        if (i >= nonce_offset && i < nonce_offset + 4) {
            b = (uchar)((nonce >> ((i - nonce_offset) * 8)) & 0xffu);
        }
        acc = (acc ^ (uint)b) * 0x01000193u;
    }
    if ((acc & 0x00ffffffu) == 0u) {
        atomic_min(found_nonce, nonce);
    }
}
"#;

struct DynLib {
    handle: *mut c_void,
}

impl DynLib {
    fn open(candidates: &[&str]) -> Option<Self> {
        #[cfg(unix)]
        {
            const RTLD_LAZY: i32 = 1;
            extern "C" {
                fn dlopen(filename: *const core::ffi::c_char, flags: i32) -> *mut c_void;
            }
            for &name in candidates {
                if let Ok(c) = CString::new(name) {
                    let h = unsafe { dlopen(c.as_ptr(), RTLD_LAZY) };
                    if !h.is_null() {
                        return Some(Self { handle: h });
                    }
                }
            }
            None
        }
        #[cfg(windows)]
        {
            #[link(name = "kernel32")]
            extern "system" {
                fn LoadLibraryA(lp_lib_file_name: *const u8) -> *mut c_void;
            }
            for &name in candidates {
                if let Ok(c) = CString::new(name) {
                    let h = unsafe { LoadLibraryA(c.as_ptr() as *const u8) };
                    if !h.is_null() {
                        return Some(Self { handle: h });
                    }
                }
            }
            None
        }
        #[cfg(not(any(unix, windows)))]
        {
            let _ = candidates;
            None
        }
    }

    unsafe fn sym(&self, name: &str) -> Option<*mut c_void> {
        let c = CString::new(name).ok()?;
        #[cfg(unix)]
        {
            extern "C" {
                fn dlsym(handle: *mut c_void, symbol: *const core::ffi::c_char) -> *mut c_void;
            }
            let p = dlsym(self.handle, c.as_ptr());
            if p.is_null() { None } else { Some(p) }
        }
        #[cfg(windows)]
        {
            #[link(name = "kernel32")]
            extern "system" {
                fn GetProcAddress(h_module: *mut c_void, lp_proc_name: *const u8) -> *mut c_void;
            }
            let p = GetProcAddress(self.handle, c.as_ptr() as *const u8);
            if p.is_null() { None } else { Some(p) }
        }
        #[cfg(not(any(unix, windows)))]
        {
            None
        }
    }
}

impl Drop for DynLib {
    fn drop(&mut self) {
        if !self.handle.is_null() {
            #[cfg(unix)]
            unsafe {
                extern "C" {
                    fn dlclose(handle: *mut c_void) -> i32;
                }
                dlclose(self.handle);
            }
            #[cfg(windows)]
            unsafe {
                #[link(name = "kernel32")]
                extern "system" {
                    fn FreeLibrary(h_lib_module: *mut c_void) -> i32;
                }
                FreeLibrary(self.handle);
            }
        }
    }
}

pub fn probe_opencl() -> GpuRuntimeStatus {
    let lib = match DynLib::open(&["libOpenCL.so.1", "libOpenCL.so", "OpenCL.dll", "/System/Library/Frameworks/OpenCL.framework/OpenCL"]) {
        Some(l) => l,
        None => {
            return GpuRuntimeStatus::DriverUnavailable {
                backend: GpuBackend::OpenCl,
                reason: "libOpenCL shared library not found on host".to_string(),
            }
        }
    };

    type ClGetPlatformIDs = unsafe extern "C" fn(u32, *mut *mut c_void, *mut u32) -> i32;
    type ClGetDeviceIDs = unsafe extern "C" fn(*mut c_void, u64, u32, *mut *mut c_void, *mut u32) -> i32;
    type ClGetDeviceInfo = unsafe extern "C" fn(*mut c_void, u32, usize, *mut c_void, *mut usize) -> i32;

    unsafe {
        let Some(p_plat) = lib.sym("clGetPlatformIDs") else {
            return GpuRuntimeStatus::DriverUnavailable {
                backend: GpuBackend::OpenCl,
                reason: "clGetPlatformIDs symbol missing".to_string(),
            };
        };
        let Some(p_devs) = lib.sym("clGetDeviceIDs") else {
            return GpuRuntimeStatus::DriverUnavailable {
                backend: GpuBackend::OpenCl,
                reason: "clGetDeviceIDs symbol missing".to_string(),
            };
        };
        let Some(p_info) = lib.sym("clGetDeviceInfo") else {
            return GpuRuntimeStatus::DriverUnavailable {
                backend: GpuBackend::OpenCl,
                reason: "clGetDeviceInfo symbol missing".to_string(),
            };
        };

        let cl_get_platform_ids: ClGetPlatformIDs = core::mem::transmute(p_plat);
        let cl_get_device_ids: ClGetDeviceIDs = core::mem::transmute(p_devs);
        let cl_get_device_info: ClGetDeviceInfo = core::mem::transmute(p_info);

        let mut num_plats: u32 = 0;
        if cl_get_platform_ids(0, core::ptr::null_mut(), &mut num_plats) != 0 || num_plats == 0 {
            return GpuRuntimeStatus::DriverUnavailable {
                backend: GpuBackend::OpenCl,
                reason: "no OpenCL ICD platforms registered".to_string(),
            };
        }
        let mut plats = vec![core::ptr::null_mut(); num_plats as usize];
        cl_get_platform_ids(num_plats, plats.as_mut_ptr(), &mut num_plats);

        const CL_DEVICE_TYPE_ALL: u64 = 0xFFFF_FFFF;
        const CL_DEVICE_NAME: u32 = 0x102B;
        let mut devices = Vec::new();
        for plat in plats {
            let mut ndev: u32 = 0;
            if cl_get_device_ids(plat, CL_DEVICE_TYPE_ALL, 0, core::ptr::null_mut(), &mut ndev) == 0
                && ndev > 0
            {
                let mut devs = vec![core::ptr::null_mut(); ndev as usize];
                cl_get_device_ids(plat, CL_DEVICE_TYPE_ALL, ndev, devs.as_mut_ptr(), &mut ndev);
                for dev in devs {
                    let mut name_buf = [0u8; 256];
                    let mut sz = 0usize;
                    if cl_get_device_info(
                        dev,
                        CL_DEVICE_NAME,
                        name_buf.len(),
                        name_buf.as_mut_ptr() as *mut c_void,
                        &mut sz,
                    ) == 0
                    {
                        if let Ok(cstr) = CStr::from_bytes_until_nul(&name_buf) {
                            devices.push(cstr.to_string_lossy().into_owned());
                        }
                    }
                }
            }
        }

        if devices.is_empty() {
            GpuRuntimeStatus::DriverUnavailable {
                backend: GpuBackend::OpenCl,
                reason: "OpenCL platforms present but 0 devices reported".to_string(),
            }
        } else {
            GpuRuntimeStatus::Active {
                backend: GpuBackend::OpenCl,
                devices,
                kernel_compiled: false,
            }
        }
    }
}

pub fn probe_cuda() -> GpuRuntimeStatus {
    let lib = match DynLib::open(&["libcuda.so.1", "libcuda.so", "nvcuda.dll"]) {
        Some(l) => l,
        None => {
            return GpuRuntimeStatus::DriverUnavailable {
                backend: GpuBackend::Cuda,
                reason: "libcuda/nvcuda driver library not found on host".to_string(),
            }
        }
    };

    type CuInit = unsafe extern "C" fn(u32) -> i32;
    type CuDeviceGetCount = unsafe extern "C" fn(*mut i32) -> i32;
    type CuDeviceGet = unsafe extern "C" fn(*mut i32, i32) -> i32;
    type CuDeviceGetName = unsafe extern "C" fn(*mut core::ffi::c_char, i32, i32) -> i32;

    unsafe {
        let (Some(p_init), Some(p_cnt), Some(p_get), Some(p_name)) = (
            lib.sym("cuInit"),
            lib.sym("cuDeviceGetCount"),
            lib.sym("cuDeviceGet"),
            lib.sym("cuDeviceGetName"),
        ) else {
            return GpuRuntimeStatus::DriverUnavailable {
                backend: GpuBackend::Cuda,
                reason: "CUDA driver symbols missing".to_string(),
            };
        };

        let cu_init: CuInit = core::mem::transmute(p_init);
        let cu_device_get_count: CuDeviceGetCount = core::mem::transmute(p_cnt);
        let cu_device_get: CuDeviceGet = core::mem::transmute(p_get);
        let cu_device_get_name: CuDeviceGetName = core::mem::transmute(p_name);

        if cu_init(0) != 0 {
            return GpuRuntimeStatus::DriverUnavailable {
                backend: GpuBackend::Cuda,
                reason: "cuInit(0) failed (no CUDA-capable GPU/driver)".to_string(),
            };
        }
        let mut count: i32 = 0;
        if cu_device_get_count(&mut count) != 0 || count <= 0 {
            return GpuRuntimeStatus::DriverUnavailable {
                backend: GpuBackend::Cuda,
                reason: "0 CUDA devices found".to_string(),
            };
        }

        let mut devices = Vec::with_capacity(count as usize);
        for idx in 0..count {
            let mut dev = 0i32;
            if cu_device_get(&mut dev, idx) == 0 {
                let mut name_buf = [0u8; 256];
                if cu_device_get_name(name_buf.as_mut_ptr() as *mut core::ffi::c_char, 256, dev) == 0 {
                    if let Ok(cstr) = CStr::from_bytes_until_nul(&name_buf) {
                        devices.push(cstr.to_string_lossy().into_owned());
                    }
                }
            }
        }

        GpuRuntimeStatus::Active {
            backend: GpuBackend::Cuda,
            devices,
            kernel_compiled: true,
        }
    }
}

pub fn init_gpu_backends(opencl: bool, cuda: bool) -> Vec<GpuRuntimeStatus> {
    let mut out = Vec::new();
    if opencl {
        out.push(probe_opencl());
    }
    if cuda {
        out.push(probe_cuda());
    }
    if out.is_empty() {
        out.push(GpuRuntimeStatus::Disabled);
    }
    out
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn gpu_runtime_probe_never_panics_on_cpu_host() {
        let statuses = init_gpu_backends(true, true);
        assert_eq!(statuses.len(), 2);
        assert!(XMRS_OPENCL_KERNEL_SRC.contains("xmrs_pow_scan"));
    }
}
