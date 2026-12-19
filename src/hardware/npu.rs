use std::fs;
use std::fs::File;
use std::io::BufRead;
use std::io::BufReader;
use std::ops::Add;
use std::os::fd::AsRawFd;

#[allow(unused)]
pub enum NPUVendor {
    AMD,
    Intel,
    Nvidia,
    Qualcomm,
    Unknown,
}

impl NPUVendor {
    pub fn to_str(self: &NPUVendor) -> &str {
        match self {
            NPUVendor::AMD => "AMD",
            NPUVendor::Intel => "Intel",
            NPUVendor::Nvidia => "Nvidia",
            NPUVendor::Qualcomm => "Qualcomm",
            _ => "",
        }
    }
}

#[allow(unused)]
pub struct NPUInfo {
    pub name: String,
    pub vendor: NPUVendor,
    pub driver: String,
}

pub fn get_npu() -> Option<NPUInfo> {
    if !fs::exists("/dev/accel/accel0").is_ok() {
        return None;
    }

    let npu_data = get_fdinfo("/dev/accel/accel0");

    if npu_data.is_none() {
        return None;
    }

    let npu_data_lines = npu_data.unwrap();
    if npu_data_lines
        .iter()
        .find(|&line| line.starts_with("drm"))
        .is_none()
    {
        return None;
    }

    let driver = npu_data_lines
        .iter()
        .find(|&item| item.to_lowercase().starts_with("drm-driver"))
        .expect("Unable to get npu driver.")
        .split(":")
        .skip(1)
        .next()
        .unwrap()
        .trim();

    let device_id_line: Vec<&str> = npu_data_lines
        .iter()
        .find(|&item| item.to_lowercase().starts_with("drm-pdev"))
        .expect("Unable to get npu device id.")
        .split(":")
        .skip(2) // strip out the leading "0000:"
        .collect();

    let device_id = device_id_line.join(":");

    let lspci_output = String::from_utf8(
        std::process::Command::new("lspci")
            .arg("-v")
            .output()
            .expect("Unknown")
            .stdout,
    )
    .expect("Unable to read shell version output.");

    let npu_pci_item = lspci_output
        .split("\n")
        .into_iter()
        .filter(|&item| item.starts_with(device_id.as_str()))
        .next()
        .expect("Unable to get npu name.")
        .split(":")
        .skip(2)
        .collect::<Vec<&str>>()
        .join("")
        .trim()
        .to_string();

    let vendor = if npu_pci_item.contains("AMD") {
        NPUVendor::AMD
    } else if npu_pci_item.contains("Intel") {
        NPUVendor::Intel
    } else if npu_pci_item.contains("Nvidia") {
        NPUVendor::Nvidia
    } else {
        NPUVendor::Unknown
    }; // TODO there is a better way to do this

    let npu_name = match vendor {
        NPUVendor::AMD => {
            let right_bracket_index = npu_pci_item.find("]").unwrap(); // Finds the "]" in "[AMD]"
            npu_pci_item
                .get(right_bracket_index.add(2)..)
                .unwrap()
                .trim()
                .to_string()
        }
        _ => npu_pci_item.to_string(),
    };

    Some(NPUInfo {
        name: npu_name,
        vendor: vendor,
        driver: driver.to_string(),
    })
}

fn get_fdinfo(device_path: &str) -> Option<Vec<String>> {
    match File::open(device_path) {
        Err(_) => None,
        Ok(device_file) => {
            let device_file_fd = device_file.as_raw_fd();

            let fdinfo_file_path = format!("/proc/self/fdinfo/{:?}", device_file_fd);
            let fdinfo_file =
                File::open(fdinfo_file_path).expect("Unable to read fdinfo for device");

            let buf = BufReader::new(fdinfo_file);

            let lines = buf.lines().flatten().collect::<Vec<String>>();

            return Some(lines);
        }
    }
}
