use super::*; // Gives access to private functions from parent

use NPUVendor;

#[cfg(test)]
pub fn mock_fetch_npu_info() -> Option<Vec<String>> {
    if !fs::exists("/dev/accel/accel0").is_ok() {
        return None;
    }

    let npu_data = get_fdinfo("/dev/accel/accel0");

    if npu_data.is_none() {
        return None;
    }

    return npu_data;
}

#[test]
fn test_parse_npu_lspci_output_amd() {
    let (name, vendor) = parse_lspci_output_for_npu(
        "c2:00.1 Signal processing controller: Advanced Micro Devices, Inc. [AMD] Phoenix/Hawk Point Neural Processing Unit",
        "c2:00.1",
    );

    assert_eq!(name, "Phoenix/Hawk Point Neural Processing Unit");
    assert_eq!(vendor, NPUVendor::AMD);
}

#[test]
fn test_parse_npu_lspci_output_intel() {
    let (name, vendor) = parse_lspci_output_for_npu(
        "00:0b.0 Processing accelerators: Intel Corporation Arrow Lake NPU (rev 01)",
        "00:0b.0",
    );

    assert_eq!(name, "Intel Corporation Arrow Lake NPU (rev 01)");
    assert_eq!(vendor, NPUVendor::Intel);
}

#[test]
fn test_parse_npu_lspci_output_none() {
    let (name, vendor) = parse_lspci_output_for_npu("", "");

    assert_eq!(name, "");
    assert_eq!(vendor, NPUVendor::Unknown);
}
