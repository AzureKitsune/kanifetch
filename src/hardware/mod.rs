pub mod cpu;
pub mod gpu;
pub mod memory;
pub mod npu;
pub mod storage;

use crate::hardware::cpu::{CPUInfo, get_cpu};
use crate::hardware::gpu::{GPUInfo, get_gpus};
use crate::hardware::memory::{MemoryInfo, get_memory};
use crate::hardware::npu::{NPUInfo, get_npu};
use crate::hardware::storage::{MountInfo, get_mounts};

pub struct HardwareInfo {
    pub cpu_info: CPUInfo, // TODO account for multiple cpus
    pub gpus_info: Option<Vec<GPUInfo>>,
    pub memory_info: MemoryInfo,
    pub mount_info: Option<Vec<MountInfo>>,
    pub npu_info: Option<NPUInfo>,
}

pub fn get_hardware_info() -> HardwareInfo {
    let full_cpu_info = get_cpu();

    let all_gpus = get_gpus();

    let mem_info = get_memory().expect("Unable to gather memory information.");
    let mount_info = get_mounts();

    let npu_info = get_npu();

    HardwareInfo {
        cpu_info: full_cpu_info,
        gpus_info: Some(all_gpus),
        memory_info: mem_info,
        mount_info,
        npu_info,
    }
}
