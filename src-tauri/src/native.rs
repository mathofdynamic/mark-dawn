//! What makes the window feel at home on Windows 11: accent colour, backdrop, fonts, snap layouts.
use serde::Serialize;

#[derive(Debug, Clone, Serialize)]
pub struct Accent {
    pub light: String,
    pub dark: String,
}

#[cfg(windows)]
mod imp {
    use super::Accent;
    use std::collections::BTreeSet;
    use windows_sys::Win32::UI::Input::KeyboardAndMouse::{SendInput, INPUT, INPUT_0, INPUT_KEYBOARD, KEYBDINPUT, KEYEVENTF_KEYUP, VK_LWIN};
    use winreg::{enums::*, RegKey};

    /// Windows keeps seven shades of the accent. Its own apps use a lighter one on dark and a darker one on light.
    pub fn accent() -> Option<Accent> {
        let key = RegKey::predef(HKEY_CURRENT_USER).open_subkey(r"Software\Microsoft\Windows\CurrentVersion\Explorer\Accent").ok()?;
        let bytes = key.get_raw_value("AccentPalette").ok()?.bytes;
        let shade = |at: usize| bytes.get(at * 4..at * 4 + 3).map(|c| format!("#{:02x}{:02x}{:02x}", c[0], c[1], c[2]));
        Some(Accent { dark: shade(1)?, light: shade(4)? })
    }

    /// Mica exists from Windows 11 on. Without it the page paints its own background.
    pub fn has_backdrop() -> bool {
        RegKey::predef(HKEY_LOCAL_MACHINE)
            .open_subkey(r"SOFTWARE\Microsoft\Windows NT\CurrentVersion")
            .and_then(|key| key.get_value::<String, _>("CurrentBuildNumber"))
            .ok()
            .and_then(|build| build.parse::<u32>().ok())
            .is_some_and(|build| build >= 22000)
    }

    const STYLES: [&str; 17] = [
        "Bold", "Italic", "Regular", "Light", "Semilight", "SemiLight", "Semibold", "SemiBold", "Black", "Medium", "Thin", "ExtraLight", "ExtraBold",
        "Oblique", "Heavy", "DemiBold", "Demibold",
    ];

    pub fn fonts() -> Vec<String> {
        let mut names = BTreeSet::new();
        for root in [HKEY_LOCAL_MACHINE, HKEY_CURRENT_USER] {
            let Ok(key) = RegKey::predef(root).open_subkey(r"SOFTWARE\Microsoft\Windows NT\CurrentVersion\Fonts") else { continue };
            // "Cambria Bold Italic (TrueType)", "Cambria & Cambria Math (TrueType)"
            for (name, _) in key.enum_values().flatten() {
                for part in name.split(" (").next().unwrap_or_default().split(" & ") {
                    let mut family = part.trim();
                    while let Some(shorter) = STYLES.iter().find_map(|style| family.strip_suffix(style).and_then(|rest| rest.strip_suffix(' '))) {
                        family = shorter;
                    }
                    if !family.is_empty() && !family.starts_with('@') && !family.ends_with(char::is_numeric) {
                        names.insert(family.to_owned());
                    }
                }
            }
        }
        names.into_iter().collect()
    }

    /// Opens the layout chooser that Windows shows above a maximise button, by pressing Win+Z.
    pub fn snap_layouts() {
        let key = |code: u16, flags: u32| INPUT {
            r#type: INPUT_KEYBOARD,
            Anonymous: INPUT_0 { ki: KEYBDINPUT { wVk: code, wScan: 0, dwFlags: flags, time: 0, dwExtraInfo: 0 } },
        };
        let z = u16::from(b'Z');
        let keys = [key(VK_LWIN, 0), key(z, 0), key(z, KEYEVENTF_KEYUP), key(VK_LWIN, KEYEVENTF_KEYUP)];
        // The array is fully initialised and its length and element size are passed as they are.
        unsafe { SendInput(keys.len() as u32, keys.as_ptr(), std::mem::size_of::<INPUT>() as i32) };
    }
}

#[cfg(not(windows))]
mod imp {
    use super::Accent;
    pub fn accent() -> Option<Accent> { None }
    pub fn has_backdrop() -> bool { false }
    pub fn fonts() -> Vec<String> { Vec::new() }
    pub fn snap_layouts() {}
}

pub use imp::*;
