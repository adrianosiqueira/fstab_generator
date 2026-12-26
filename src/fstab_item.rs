use crate::util;

#[derive(Debug)]
pub struct FstabItem {
    uuid: String,
    mount_point: String,
    file_system: String,
    mount_options: String,
    dump: String,
    fsck: String,
    is_partition: bool,
}

impl FstabItem {
    pub fn root(uuid: impl Into<String>, file_system: impl Into<String>) -> Self {
        Self {
            uuid: util::extract_value(uuid),
            mount_point: "/".to_string(),
            file_system: util::extract_value(file_system),
            mount_options: "defaults,noatime".to_string(),
            dump: "0".to_string(),
            fsck: "1".to_string(),
            is_partition: true,
        }
    }

    pub fn mount(
        uuid: impl Into<String>,
        mount_point: impl Into<String>,
        file_system: impl Into<String>,
    ) -> Self {
        Self {
            uuid: util::extract_value(uuid),
            mount_point: format!("/mnt/{}", util::extract_value(mount_point)),
            file_system: util::extract_value(file_system),
            mount_options: "defaults,noatime,nofail".to_string(),
            dump: "0".to_string(),
            fsck: "0".to_string(),
            is_partition: true,
        }
    }

    pub fn efi(uuid: impl Into<String>) -> Self {
        Self {
            uuid: util::extract_value(uuid),
            mount_point: "/boot/efi".to_string(),
            file_system: "vfat".to_string(),
            mount_options: "umask=0077,shortname=winnt".to_string(),
            dump: "0".to_string(),
            fsck: "2".to_string(),
            is_partition: true,
        }
    }

    pub fn swapfile() -> Self {
        Self {
            uuid: "/swapfile".to_string(),
            mount_point: "none".to_string(),
            file_system: "swap".to_string(),
            mount_options: "defaults,nofail,pri=1".to_string(),
            dump: "0".to_string(),
            fsck: "0".to_string(),
            is_partition: false,
        }
    }

    pub fn widths_tuple(&self) -> (usize, usize, usize, usize, usize, usize) {
        (
            self.uuid.len(),
            self.mount_point.len(),
            self.file_system.len(),
            self.mount_options.len(),
            self.dump.len(),
            self.fsck.len(),
        )
    }

    pub fn uuid(&self) -> &str {
        &self.uuid
    }

    pub fn mount_point(&self) -> &str {
        &self.mount_point
    }

    pub fn file_system(&self) -> &str {
        &self.file_system
    }

    pub fn mount_options(&self) -> &str {
        &self.mount_options
    }

    pub fn dump(&self) -> &str {
        &self.dump
    }

    pub fn fsck(&self) -> &str {
        &self.fsck
    }

    pub fn is_partition(&self) -> bool {
        self.is_partition
    }
}
