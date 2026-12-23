//! Removes mark-dawn 1.0 and 2.x. The installer starts the app with `--remove-old` and administrator rights.
//!
//! The uninstaller of 2.x is a 32-bit program that deletes its entry from the wrong half of the
//! registry, so running it alone leaves mark-dawn in the list of installed apps for good.
use std::{fs, io, os::windows::process::CommandExt, path::PathBuf, process::Command};
use winreg::{enums::*, RegKey};

const ENTRY: &str = r"Software\Microsoft\Windows\CurrentVersion\Uninstall\b8f40be2-c04d-580c-98d2-3835b353afe0";
const FOLDER: &str = r"Software\mark-dawn\Rust";

pub fn remove() -> io::Result<()> {
    let machine = RegKey::predef(HKEY_LOCAL_MACHINE);
    // Taken from the part of the registry only administrators can write, never from the command line.
    let entry = match machine.open_subkey(ENTRY) {
        Ok(entry) => entry,
        Err(error) if error.kind() == io::ErrorKind::NotFound => return Ok(()),
        Err(error) => return Err(error),
    };
    let command: String = entry.get_value("UninstallString")?;
    let uninstaller = PathBuf::from(command.trim_start_matches('"').split('"').next().unwrap_or_default());

    if let (true, Some(folder)) = (uninstaller.is_file(), uninstaller.parent()) {
        // `_?=` keeps it in this process, so it can be waited for. It must come last and unquoted.
        Command::new(&uninstaller).raw_arg(format!("/S /allusers _?={}", folder.display())).status()?;
        if folder.join("mark-dawn.exe").exists() {
            return Err(io::Error::other("The previous version is still in use."));
        }
        // In this mode it cannot delete itself. The folder goes only when nothing else is in it.
        fs::remove_file(&uninstaller)?;
        let _ = fs::remove_dir(folder);
    }
    drop(entry);
    let _ = machine.delete_subkey_all(FOLDER);
    let _ = machine.delete_subkey(r"Software\mark-dawn");
    match machine.delete_subkey_all(ENTRY) {
        Err(error) if error.kind() != io::ErrorKind::NotFound => Err(error),
        _ => Ok(()),
    }
}
