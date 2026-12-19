use std::fs::File;
use std::io::BufRead;
use std::io::BufReader;
use std::os::fd::AsRawFd;

pub fn get_fdinfo(device_path: &str) -> Option<Vec<String>> {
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
