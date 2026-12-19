use std::fmt::Debug;

#[cfg(test)]
#[path = "cpu_tests.rs"]
mod tests;

#[cfg(test)]
use crate::hardware::cpu::tests::{
    mock_fetch_cpu_boost as fetch_cpu_boost, mock_fetch_smt_info as fetch_smt_info,
};

fn fetch_cpu_info() -> Result<String, std::io::Error> {
    return std::fs::read_to_string("/proc/cpuinfo");
}

#[cfg(not(test))]
fn fetch_smt_info() -> Result<String, std::io::Error> {
    return std::fs::read_to_string("/sys/devices/system/cpu/smt/active");
}

#[cfg(not(test))]
fn fetch_cpu_boost() -> Result<String, std::io::Error> {
    return std::fs::read_to_string("/sys/devices/system/cpu/cpufreq/boost");
}

#[allow(unused)]
#[derive(PartialEq, Eq, Debug)]
pub enum CPUVendor {
    AMD,
    Intel,
    Nvidia,
    Qualcomm,
    Unknown,
}

impl CPUVendor {
    pub fn from_str(value: &str) -> CPUVendor {
        match value {
            "AuthenticAMD" => CPUVendor::AMD,
            "GenuineIntel" => CPUVendor::Intel,
            _ => CPUVendor::Unknown,
        }
    }

    pub fn to_str(self: &CPUVendor) -> &str {
        match self {
            CPUVendor::AMD => "AMD",
            CPUVendor::Intel => "Intel",
            CPUVendor::Qualcomm => "Qualcomm",
            _ => "",
        }
    }
}
#[allow(unused)]
#[derive(PartialEq, Eq, Debug)]
pub struct CPUInfo {
    pub name: String,
    pub core_count: i32,
    pub thread_count: i32,
    pub vendor: CPUVendor,
    pub is_smt_enabled: bool,
    pub is_turbo_boost_enabled: bool,
}

pub fn get_cpu() -> CPUInfo {
    let cpu_info = fetch_cpu_info();
    return parse_cpu_info(cpu_info);
}

fn parse_cpu_info(cpu_info: Result<String, std::io::Error>) -> CPUInfo {
    let (cpu_name, core_count, thread_count, vendor) = match cpu_info {
        Err(_e) => ("N/A".to_string(), -1, -1, CPUVendor::Unknown),
        Ok(contents) => {
            let all_procs: Vec<_> = contents.split_terminator("\n\n").collect();

            let first_proc = all_procs.get(0);
            if first_proc.is_none() {
                ("N/A".to_string(), -1, -1, CPUVendor::Unknown);
            }

            let lines: Vec<_> = first_proc
                .unwrap()
                .split_terminator("\n")
                .map(|line| line.trim())
                .collect();
            let cpu_name_line = lines.iter().find(|&item| item.starts_with("model name"));
            let cpu_name = match cpu_name_line {
                Some(val) => val
                    .split(":")
                    .nth(1)
                    .expect("Can't read cpu name.")
                    .trim()
                    .to_string(),
                None => "N/A".to_string(),
            };

            let core_count_line = lines.iter().find(|&item| item.starts_with("cpu cores"));
            let core_count = match core_count_line {
                Some(val) => val
                    .split(":")
                    .nth(1)
                    .expect("Can't read cpu core count.")
                    .trim()
                    .parse()
                    .expect("Can't parse cpu core count."),
                None => -1,
            };

            let thread_count_line = lines.iter().find(|&item| item.starts_with("siblings"));
            let thread_count = match thread_count_line {
                Some(val) => val
                    .split(":")
                    .nth(1)
                    .expect("Can't read cpu thread count.")
                    .trim()
                    .parse()
                    .expect("Can't parse cpu thread count."),
                None => -1,
            };

            let vendor_line = lines.iter().find(|&item| item.starts_with("vendor_id"));
            let vendor = match vendor_line {
                Some(val) => CPUVendor::from_str(
                    val.split(":")
                        .nth(1)
                        .expect("Can't read vendor name.")
                        .trim(),
                ),
                None => CPUVendor::Unknown,
            };

            (cpu_name, core_count, thread_count, vendor)
        }
    };

    // https://unix.stackexchange.com/a/522295
    let is_smt_enabled = match fetch_smt_info() {
        Err(_e) => false, // Assume false on error. TODO handle this better
        Ok(contents) => contents.trim() == "1",
    }; // this could be inferred from core_count == thread_count

    // https://www.kernel.org/doc/Documentation/cpu-freq/boost.txt
    let is_turbo_boost_enabled = match fetch_cpu_boost() {
        Err(_) => false, // Assume false
        Ok(contents) => contents.trim() == "1",
    };

    let mut formatted_cpu_name = cpu_name.clone();

    // TODO handle Intel, Nvidia and other CPUs
    match vendor {
        CPUVendor::AMD => {
            if cpu_name.contains("Radeon") {
                // Handle Ryzen iGPU

                let name_split = if cpu_name.contains("w/ Radeon") {
                    cpu_name.split("w/ Radeon").collect::<Vec<_>>()
                } else {
                    cpu_name.split("with Radeon").collect::<Vec<_>>()
                }; // Strips igpu name out

                formatted_cpu_name = name_split
                    .get(0)
                    .expect("Unable to parse cpu name.")
                    .trim()
                    .to_string();
            } else if cpu_name.contains("-Core Processor") {
                let name_split = cpu_name.split("-Core Processor").collect::<Vec<_>>();
                formatted_cpu_name = name_split
                    .get(0)
                    .unwrap()
                    .split(' ')
                    .take(4)
                    .collect::<Vec<_>>()
                    .join(" ");
            }
        }
        CPUVendor::Intel => {}
        CPUVendor::Nvidia => {}
        CPUVendor::Qualcomm => {}
        _ => {}
    }

    return CPUInfo {
        name: formatted_cpu_name,
        core_count,
        thread_count,
        vendor,
        is_smt_enabled,
        is_turbo_boost_enabled,
    };
}
