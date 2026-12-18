use super::*; // Gives access to private functions from parent

#[cfg(test)]
pub fn mock_fetch_smt_info() -> Result<String, std::io::Error> {
    return Ok(String::from("0"));
}

#[cfg(test)]
pub fn mock_fetch_cpu_boost() -> Result<String, std::io::Error> {
    return Ok(String::from("1"));
}

#[test]
fn test_parse_cpu_info_1() {
    assert_eq!(
        parse_cpu_info(Ok(String::from(
            "model name      : Intel(R) Core(TM) Ultra 9 285H
             vendor_id       : GenuineIntel
             cpu cores       : 16
             siblings        : 16
        ",
        ))),
        CPUInfo {
            cpu_name: "Intel(R) Core(TM) Ultra 9 285H".to_string(),
            core_count: 16,
            thread_count: 16,
            vendor: CPUVendor::Intel,
            is_smt_enabled: false,
            is_turbo_boost_enabled: true
        }
    );
}

#[test]
fn test_parse_cpu_info_2() {
    assert_eq!(
        parse_cpu_info(Ok(String::from(
            "model name	: AMD Ryzen 7 7840U w/ Radeon  780M Graphics
             vendor_id	: AuthenticAMD
             cpu cores	: 8
             siblings	: 16
        ",
        ))),
        CPUInfo {
            cpu_name: "AMD Ryzen 7 7840U".to_string(),
            core_count: 8,
            thread_count: 16,
            vendor: CPUVendor::AMD,
            is_smt_enabled: mock_fetch_smt_info().unwrap() == "1",
            is_turbo_boost_enabled: true
        }
    );
}

#[test]
fn test_parse_cpu_info_3() {
    assert_eq!(
        parse_cpu_info(Ok(String::from(
            "vendor_id     : AuthenticAMD
             cpu family    : 25
             model name    : AMD Ryzen 9 5950X 16-Core Processor
             siblings      : 32
             cpu cores     : 16
        ",
        ))),
        CPUInfo {
            cpu_name: "AMD Ryzen 9 5950X".to_string(),
            core_count: 16,
            thread_count: 32,
            vendor: CPUVendor::AMD,
            is_smt_enabled: mock_fetch_smt_info().unwrap() == "1",
            is_turbo_boost_enabled: true
        }
    );
}
