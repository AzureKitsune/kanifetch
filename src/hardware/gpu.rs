use regex::Regex;
use which::which;

#[cfg(test)]
#[path = "gpu_tests.rs"]
mod tests;

#[allow(unused)]
#[derive(PartialEq, Debug)]
pub enum GPUVendor {
    AMD,
    Intel,
    Nvidia,
    Qualcomm,
    Unknown,
}

#[allow(unused)]
impl GPUVendor {
    pub fn from_str(value: &str) -> GPUVendor {
        match value {
            "AMD" => GPUVendor::AMD,
            "Intel" => GPUVendor::Intel,
            "Nvidia" => GPUVendor::Nvidia,
            _ => GPUVendor::Unknown,
        }
    }

    pub fn to_str(self: &GPUVendor) -> &str {
        match self {
            GPUVendor::AMD => "AMD",
            GPUVendor::Intel => "Intel",
            GPUVendor::Nvidia => "Nvidia",
            GPUVendor::Qualcomm => "Qualcomm",
            _ => "",
        }
    }
}

#[allow(unused)]
pub struct GPUInfo {
    pub name: String,
    pub vendor: GPUVendor,
    pub is_discrete: bool,
    pub vram: Option<String>,
}

fn parse_mesa_gpu_glxinfo_output(output: &str) -> Vec<GPUInfo> {
    let mut detected_gpus: Vec<GPUInfo> = Vec::new();
    let device_name_info_re = Regex::new(r"(?mus)\(.+?\)").unwrap();

    let render_block_re = Regex::new(r"(?mus)(^|\t*)Extended renderer info.+?Memory info");
    let re_iter = render_block_re.unwrap();
    let matches = re_iter.find_iter(output);

    for block_match in matches {
        let result = block_match.as_str();

        // TODO use regex capture groups

        let all_lines: Vec<_> = result.split_terminator("\n").collect();
        let mut all_lines_iter = all_lines.iter();

        let device_line = all_lines_iter
            .find(|&item| item.trim().starts_with("Device"))
            .expect("Unable to read device name.");
        let device_name = device_line
            .trim()
            .split(":")
            .collect::<Vec<_>>()
            .get(1)
            .expect("Unable to parse device name.")
            .trim();

        let video_mem_line = all_lines_iter
            .find(|&item| item.trim().starts_with("Video memory"))
            .expect("Unable to read video memory.");
        let video_mem = video_mem_line
            .trim()
            .split(":")
            .collect::<Vec<_>>()
            .get(1)
            .expect("Unable to parse video memory.")
            .trim()
            .split(" ")
            .nth(0)
            .unwrap_or("N/A")
            .trim();

        let unified_mem_line = all_lines_iter
            .find(|&item| item.trim().starts_with("Unified memory"))
            .expect("Unable to read unified memory.");
        let unified_mem = unified_mem_line
            .trim()
            .split(":")
            .collect::<Vec<_>>()
            .get(1)
            .expect("Unable to parse unified memory.")
            .trim()
            .split(" ")
            .nth(0)
            .unwrap_or("N/A")
            .trim();

        let is_discrete = match unified_mem {
            // Assume unified memory = integrated gpu
            "yes" => false,
            _ => true,
        };

        let vendor = if device_name.contains("AMD") || device_name.contains("ATI") {
            GPUVendor::AMD
        } else if device_name.contains("Intel") {
            GPUVendor::Intel
        } else {
            GPUVendor::Unknown
        };

        let formatted_device_name = match vendor {
            GPUVendor::AMD => device_name_info_re
                .replace_all(device_name, "")
                .trim()
                .to_string(),
            GPUVendor::Intel => device_name.replace("(R)", ""),
            _ => device_name.to_string(),
        };

        // TODO maybe grab fdinfo from "/dev/dri/card1", etc
        // let f = get_fdinfo("/dev/dri/card1");
        // println!("{}", f.unwrap().join("\n"));

        detected_gpus.push(GPUInfo {
            name: formatted_device_name.to_string(),
            vendor: vendor,
            is_discrete: is_discrete,
            vram: Some(video_mem.to_string()),
        });
    }

    return detected_gpus;
}

pub fn get_gpus() -> Vec<GPUInfo> {
    let mut detected_gpus = Vec::new();
    if std::path::Path::new("/proc/driver/nvidia/gpus/*/information").exists() {
        // handle Nvidia dGPUs

        let nvidia_device_re = Regex::new(r"(?mus)^Model\:.+?GPU Excluded\:.+?(Yes|No)").unwrap();

        let is_nvidia_smi_installed = which("nvidia-smi").is_ok();

        match std::fs::read_to_string("/proc/driver/nvidia/gpus/*/information") {
            Err(_e) => {}
            Ok(contents) => {
                for gpu_block in nvidia_device_re.find_iter(&contents) {
                    let mut gpu_block_lines = gpu_block.as_str().split_terminator("\n");

                    let model = gpu_block_lines
                        .find(|&item| item.starts_with("Model:"))
                        .unwrap();

                    let uuid = gpu_block_lines
                        .find(|&item| item.starts_with("GPU UUID:"))
                        .unwrap();

                    let vram = if is_nvidia_smi_installed {
                        let nvidia_smi_output = String::from_utf8(
                            std::process::Command::new("nvidia-smi")
                                .arg("-i")
                                .arg(uuid)
                                .arg("--query-gpu=memory.total")
                                .arg("--format=csv,noheader")
                                .output()
                                .expect("Unable to get nvidia-smi info.")
                                .stdout,
                        )
                        .expect("Unable to parse nvidia-smi info output.")
                        .replace(" ", "");

                        Some(nvidia_smi_output)
                    } else {
                        None
                    };

                    detected_gpus.push(GPUInfo {
                        name: model.to_string(),
                        vendor: GPUVendor::Nvidia,
                        is_discrete: true, // TODO handle future nvidia igpus
                        vram: vram,
                    });
                }
            }
        }
    }

    // detect AMD and Intel (d/i)GPUs via mesa. TODO handle llvmpipe (aka cpu/software rendering)
    if which("glxinfo").is_ok() {
        let glxinfo_output = String::from_utf8(
            std::process::Command::new("glxinfo")
                .arg("-B")
                .output()
                .expect("Unable to get opengl info.")
                .stdout,
        )
        .expect("Unable to parse opengl info output.");

        detected_gpus.append(&mut parse_mesa_gpu_glxinfo_output(&glxinfo_output));
    }

    return detected_gpus;
}
