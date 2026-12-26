use crate::fstab_item::FstabItem;
use std::fs::OpenOptions;
use std::io;
use std::io::{BufRead, BufReader};

pub fn is_root() -> Result<bool, io::Error> {
    let proc_file = OpenOptions::new().read(true).open("/proc/self/status")?;
    let reader = BufReader::new(proc_file);

    for line in reader.lines() {
        let line = line?;

        if !line.starts_with("Uid:") {
            continue;
        }

        let uid = line.split_whitespace().nth(1).unwrap_or_else(|| "");
        return Ok(uid == "0");
    }

    Ok(false)
}

pub fn calculate_columns_width(items: &Vec<FstabItem>) -> (usize, usize, usize, usize) {
    items.iter().map(|item| item.widths_tuple()).fold(
        (0, 0, 0, 0),
        |(a1, b1, c1, d1), (a2, b2, c2, d2, _, _)| {
            // Ignore the last two widths from item's tuple
            (a1.max(a2), b1.max(b2), c1.max(c2), d1.max(d2))
        },
    )
}

pub fn extract_value(key_value_pair: impl Into<String>) -> String {
    let input_string = key_value_pair.into();

    input_string
        .split_once("=")
        .map(|(_, v)| v)
        .map(|s| s.trim_matches('"'))
        .map(|s| s.to_string())
        .unwrap_or_else(|| input_string)
}
