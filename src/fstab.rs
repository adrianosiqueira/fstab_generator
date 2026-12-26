use crate::fstab_item::FstabItem;
use crate::util;
use std::fs::OpenOptions;
use std::io;
use std::io::{BufRead, BufReader, BufWriter, Write};
use std::path::Path;

#[derive(Debug)]
pub struct Fstab {
    items: Vec<FstabItem>,
}

impl Fstab {
    pub fn new() -> Self {
        Self { items: Vec::new() }
    }

    pub fn load_data_from_fstab_file(&mut self, path: &str) -> Result<(), io::Error> {
        let fstab_file = OpenOptions::new().read(true).open(path)?;
        let reader = BufReader::new(fstab_file);

        for line in reader.lines() {
            let line = line?;
            let mut line_parts = line.split_whitespace();

            let (Some(uuid), Some(mount_point), Some(file_system), Some(_), Some(_), Some(_), None) = (
                line_parts.next(),
                line_parts.next(),
                line_parts.next(),
                line_parts.next(),
                line_parts.next(),
                line_parts.next(),
                line_parts.next(),
            ) else {
                // This line is malformed. Jump to the next.
                continue;
            };

            let fstab_item = match mount_point {
                "/" => FstabItem::root(uuid, file_system),
                "/boot/efi" => FstabItem::efi(uuid),
                _ => {
                    // This line is not of interest. Jump to the next.
                    continue;
                }
            };

            self.items.push(fstab_item);
        }

        Ok(())
    }

    pub fn load_data_from_blkid_file(&mut self, path: &str) -> Result<(), io::Error> {
        let blkid_file = OpenOptions::new().read(true).open(path)?;
        let reader = BufReader::new(blkid_file);

        'lines: for line in reader.lines() {
            let line = line?;

            for item in &self.items {
                if line.contains(item.uuid()) {
                    // This line is already mapped. Jump to the next.
                    continue 'lines;
                }
            }

            let mut line_parts = line.split_whitespace();
            let (Some(_), Some(label), Some(uuid), Some(_), Some(file_system), Some(_), None) = (
                line_parts.next(),
                line_parts.next(),
                line_parts.next(),
                line_parts.next(),
                line_parts.next(),
                line_parts.next(),
                line_parts.next(),
            ) else {
                // This line is malformed. Jump to the next.
                continue;
            };

            let fstab_item = FstabItem::mount(uuid, label, file_system);
            self.items.push(fstab_item);
        }

        Ok(())
    }

    pub fn persist_content_to_file(&self, path: &str) -> Result<(), io::Error> {
        let fstab_file = OpenOptions::new().write(true).truncate(true).open(path)?;

        let mut writer = BufWriter::new(fstab_file);
        write!(writer, "{}", self.format_to_persist())?;
        writer.flush()
    }

    pub fn add_swapfile_if_present(&mut self) {
        let swapfile = Path::new("/swapfile");

        if swapfile.is_file() {
            let fstab_item = FstabItem::swapfile();
            self.items.push(fstab_item);
        }
    }

    pub fn add_item(&mut self, item: FstabItem) {
        self.items.push(item);
    }

    fn format_to_persist(&self) -> String {
        let (uuid_width, mount_point_width, file_system_width, mount_options_width) =
            util::calculate_columns_width(&self.items);

        let mut result = String::new();

        for item in &self.items {
            let uuid = if item.is_partition() {
                format!("UUID={:<uuid_width$}", item.uuid())
            } else {
                // Adds 5 to compensate the missing 'UUID=' prefix.
                let uuid_width = uuid_width + 5;
                format!("{:<uuid_width$}", item.uuid())
            };

            let line = format!(
                "{} {:<mount_point_width$} {:<file_system_width$} {:<mount_options_width$} {} {}\n",
                uuid,
                item.mount_point(),
                item.file_system(),
                item.mount_options(),
                item.dump(),
                item.fsck(),
            );

            result.push_str(line.as_str());
        }

        result
    }
}
