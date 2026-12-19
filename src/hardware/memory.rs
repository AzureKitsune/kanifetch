#[allow(unused)]
pub struct MemoryInfo {
    pub total_mem: usize,
    // pub free_mem: usize,
    pub available_mem: usize,
    pub used_mem: usize,

    pub total_swap: usize,
    pub used_swap: usize,
}

pub fn get_memory() -> Result<MemoryInfo, &'static str> {
    let mem_info = std::fs::read_to_string("/proc/meminfo");

    match mem_info {
        Err(_) => Err("Unable to retrieve memory information."),
        Ok(contents) => {
            let all_lines: Vec<_> = contents.split_terminator("\n").collect();
            let mut all_lines_iter = all_lines.iter();

            let total_mem_line = all_lines_iter
                .find(|&item| item.starts_with("MemTotal"))
                .expect("Unable to read total memory.");
            let total_mem = total_mem_line
                .split(":")
                .collect::<Vec<_>>()
                .get(1)
                .expect("Unable to parse total memory.")
                .trim()
                .split(" ")
                .nth(0)
                .unwrap_or("0")
                .trim()
                .parse()
                .unwrap_or(0);

            let available_mem_line = all_lines_iter
                .find(|&item| item.starts_with("MemAvailable"))
                .expect("Unable to read available memory.");
            let available_mem = available_mem_line
                .split(":")
                .collect::<Vec<_>>()
                .get(1)
                .expect("Unable to parse available memory.")
                .trim()
                .split(" ")
                .nth(0)
                .unwrap_or("0")
                .trim()
                .parse()
                .unwrap_or(0);

            let total_swap_line = all_lines_iter
                .find(|&item| item.starts_with("SwapTotal"))
                .expect("Unable to read total swap memory.");
            let total_swap = total_swap_line
                .split(":")
                .collect::<Vec<_>>()
                .get(1)
                .expect("Unable to parse total swap memory.")
                .trim()
                .split(" ")
                .nth(0)
                .unwrap_or("0")
                .trim()
                .parse()
                .unwrap_or(0);

            let swap_free_line = all_lines_iter
                .find(|&item| item.starts_with("SwapFree"))
                .expect("Unable to read free swap memory.");
            let swap_free = swap_free_line
                .split(":")
                .collect::<Vec<_>>()
                .get(1)
                .expect("Unable to parse free swap memory.")
                .trim()
                .split(" ")
                .nth(0)
                .unwrap_or("0")
                .trim()
                .parse()
                .unwrap_or(0);

            Ok(MemoryInfo {
                total_mem: total_mem as usize,
                available_mem: available_mem as usize,
                used_mem: (total_mem - available_mem) as usize,
                total_swap: total_swap as usize,
                used_swap: (total_swap - swap_free) as usize,
            })
        }
    }
}
