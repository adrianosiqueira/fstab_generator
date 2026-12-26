use crate::fstab::Fstab;
use std::process;

pub mod fstab;
pub mod fstab_item;
pub mod util;

fn main() {
    match util::is_root() {
        Ok(is_root) if is_root == false => {
            println!("This app needs administrative permissions.");
            process::exit(1);
        }
        Err(error) => {
            println!("Failed to check permissions: {error:#?}");
            process::exit(1);
        }
        _ => {
            // The permission was checked and granted successfully.
        }
    }

    let parameters: Vec<String> = std::env::args().collect();

    let (Some(fstab_path), Some(blkid_path)) = (parameters.get(1), parameters.get(2)) else {
        println!("Usage:");
        println!("sudo ./fstab_generator <path_to_fstab> <path_to_blkid>");
        process::exit(1);
    };

    let mut fstab = Fstab::new();

    if let Err(error) = fstab.load_data_from_fstab_file(&fstab_path) {
        println!("Failed to load the fstab file: {error:#?}");
        process::exit(1);
    }

    if let Err(error) = fstab.load_data_from_blkid_file(&blkid_path) {
        println!("Failed to load the blkid file: {error:#?}");
        process::exit(1);
    }

    fstab.add_swapfile_if_present();

    if let Err(error) = fstab.persist_content_to_file(fstab_path) {
        println!("Failed to write to the fstab file: {error:#?}");
        process::exit(0);
    }

    process::exit(0);
}
