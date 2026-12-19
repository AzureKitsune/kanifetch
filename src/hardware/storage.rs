#[allow(unused)]
pub struct MountInfo {
    pub mount_point: String,
    pub source: String,
    pub filesystem: String,
}

pub fn get_mounts() -> Option<Vec<MountInfo>> {
    let wrapped_mounts = std::fs::read_to_string("/proc/mounts");
    match wrapped_mounts {
        Err(_) => None,
        Ok(contents) => {
            let mut detected_mounts: Vec<_> = Vec::new();
            let mut added_sources: Vec<String> = Vec::new();
            let all_mounts: Vec<_> = contents.split_terminator("\n").collect();
            for mount in all_mounts {
                let mount_parts = mount.split(' ').collect::<Vec<&str>>();
                let source = mount_parts.get(0).unwrap();
                let mount_point = mount_parts.get(1).unwrap();
                let filesystem = mount_parts.get(2).unwrap();
                if source.starts_with("/dev") && !added_sources.contains(&source.to_string()) {
                    detected_mounts.push(MountInfo {
                        mount_point: mount_point.to_string(),
                        source: source.to_string(),
                        filesystem: filesystem.to_string(),
                    });
                    added_sources.push(source.to_string());
                }
            }

            Some(detected_mounts)
        }
    }
}
