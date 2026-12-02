// The launcher's program as a library: the answers to the page's requests (`api`) and what they read from Windows
// (`system`). app's own binary puts a window of tao and wry in front of them; native puts its own native window in
// front of the same answers.

pub mod api;
pub mod icon;
pub mod system;

use std::path::{Path, PathBuf};

// The pack repository the launcher drives, when --repo does not name it: the first folder above the program with
// scripts\common.ps1. It holds in a prod copy, where Outpost Tools is built inside the pack's snapshot; anywhere
// else the pack's own scripts pass --repo.
pub fn find_repo() -> Option<PathBuf> {
    let exe = std::env::current_exe().ok()?;
    exe.ancestors().find(|dir| dir.join("scripts").join("common.ps1").exists()).map(Path::to_path_buf)
}

// Where a copy without a pack repository keeps everything it writes: `data` beside the program, so that a folder
// handed to someone is the whole of it and removing the folder removes it all.
pub fn standalone_data() -> Option<PathBuf> {
    Some(std::env::current_exe().ok()?.parent()?.join("data"))
}

// Whether the program runs from inside a zip. Windows Explorer starts a program opened in a zip from a temporary
// folder named after it (`Temp1_outpost-tools.zip`): nothing written beside it would stay, and the files it needs
// are not there. A folder is compared whole, so `my.zipper` is not one.
pub fn run_from_zip(exe: &Path) -> bool {
    exe.components().any(|part| part.as_os_str().to_string_lossy().to_lowercase().ends_with(".zip"))
}

// Outpost Tools' own folder: the first folder above the program that holds the page, index.html. The page is read
// from there at each load, so a change to it needs no rebuild.
pub fn find_home() -> Option<PathBuf> {
    let exe = std::env::current_exe().ok()?;
    exe.ancestors().find(|dir| dir.join("index.html").exists()).map(Path::to_path_buf)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_program_inside_a_zip_is_known_by_the_folder_explorer_makes() {
        assert!(run_from_zip(Path::new(r"C:\Users\someone\AppData\Local\Temp\Temp1_outpost-tools-0.3.0.zip\outpost-tools\outpost-tools.exe")));
        assert!(run_from_zip(Path::new(r"C:\Code\Temp\X.ZIP\a.exe")));
        assert!(!run_from_zip(Path::new(r"C:\Code\outpost-tools\outpost-tools.exe")));
        assert!(!run_from_zip(Path::new(r"C:\Code\my.zipper\a.exe")));
    }
}
