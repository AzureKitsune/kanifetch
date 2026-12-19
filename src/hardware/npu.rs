use crate::utils::get_fdinfo;
use std::fs;
use std::ops::Add;

#[allow(unused)]
#[derive(PartialEq, Debug)]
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

#[cfg(test)]
#[path = "npu_tests.rs"]
mod tests;

#[cfg(test)]
use crate::hardware::npu::tests::mock_fetch_npu_info as fetch_npu_info;

#[cfg(not(test))]
fn fetch_npu_info() -> Option<Vec<String>> {
    if !fs::exists("/dev/accel/accel0").is_ok() {
        return None;
    }

    let npu_data = get_fdinfo("/dev/accel/accel0");

    if npu_data.is_none() {
        return None;
    }

    return npu_data;
}

fn parse_lspci_output_for_npu(output: &str, device_id: &str) -> (String, NPUVendor) {
    let npu_pci_item = output
        .split("\n")
        .into_iter()
        .filter(|&item| item.starts_with(device_id))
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

    let npu_name: String = match vendor {
        NPUVendor::AMD => {
            let right_bracket_index = npu_pci_item.find("]").unwrap(); // Finds the "]" in "[AMD]"
            npu_pci_item
                .get(right_bracket_index.add(2)..)
                .unwrap()
                .trim()
                .to_string()
        }
        NPUVendor::Intel => npu_pci_item
            .split("Intel Corporation") // Strip out vendor name
            .nth(1)
            .unwrap()
            .trim()
            .to_string(),
        _ => npu_pci_item.to_string(),
    };

    return (npu_name, vendor);
}

pub fn get_npu() -> Option<NPUInfo> {
    let npu_data = fetch_npu_info();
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
    .expect("Unable to read lspci output.");

    let (npu_name, vendor) = parse_lspci_output_for_npu(&lspci_output, &device_id);

    return Some(NPUInfo {
        name: npu_name,
        vendor: vendor,
        driver: driver.to_string(),
    });
}
