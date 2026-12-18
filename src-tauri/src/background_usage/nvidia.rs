//! Optional utilization counter for a Windows host with a single NVIDIA GPU.

use libloading::os::windows::Library;
use std::ffi::c_void;
use std::ptr;

type Device = *mut c_void;
type Status = i32;
type Init = unsafe extern "C" fn() -> Status;
type Count = unsafe extern "C" fn(*mut u32) -> Status;
type ByIndex = unsafe extern "C" fn(u32, *mut Device) -> Status;
type ReadUsage = unsafe extern "C" fn(Device, *mut Utilization) -> Status;

#[repr(C)]
#[derive(Default)]
struct Utilization {
    gpu: u32,
    memory: u32,
}

pub(super) struct GpuUsage {
    _library: Library,
    shutdown: Init,
    count: Count,
    by_index: ByIndex,
    read_usage: ReadUsage,
}

impl GpuUsage {
    pub(super) fn open() -> Option<Self> {
        // Load the installed driver from System32. The library stays loaded
        // until after Drop calls the matching shutdown function.
        unsafe {
            const LOAD_LIBRARY_SEARCH_SYSTEM32: u32 = 0x800;
            let library =
                Library::load_with_flags("nvml.dll", LOAD_LIBRARY_SEARCH_SYSTEM32).ok()?;
            let init = *library.get::<Init>(b"nvmlInit_v2\0").ok()?;
            let shutdown = *library.get::<Init>(b"nvmlShutdown\0").ok()?;
            let count = *library.get::<Count>(b"nvmlDeviceGetCount_v2\0").ok()?;
            let by_index = *library
                .get::<ByIndex>(b"nvmlDeviceGetHandleByIndex_v2\0")
                .ok()?;
            let read_usage = *library
                .get::<ReadUsage>(b"nvmlDeviceGetUtilizationRates\0")
                .ok()?;
            if init() != 0 {
                return None;
            }
            Some(Self {
                _library: library,
                shutdown,
                count,
                by_index,
                read_usage,
            })
        }
    }

    pub(super) fn percent(&self) -> Option<u8> {
        let mut count = 0;
        let mut device = ptr::null_mut();
        let mut usage = Utilization::default();
        // Without a worker-provided UUID, device zero is unambiguous only
        // on a single-GPU NVIDIA host. Never treat a missing counter as idle.
        unsafe {
            if (self.count)(&mut count) != 0
                || count != 1
                || (self.by_index)(0, &mut device) != 0
                || (self.read_usage)(device, &mut usage) != 0
            {
                return None;
            }
        }
        (usage.gpu <= 100).then_some(usage.gpu as u8)
    }
}

impl Drop for GpuUsage {
    fn drop(&mut self) {
        unsafe {
            (self.shutdown)();
        }
    }
}
