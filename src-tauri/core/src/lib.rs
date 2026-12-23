//! File access for mark-dawn. No UI code, so it can be tested on its own.
mod save;

use encoding_rs::{Encoding, UTF_16BE, UTF_16LE, UTF_8};
use serde::{Deserialize, Serialize};
use std::{
    fs, io,
    path::{Path, PathBuf},
};

const MAX_BYTES: u64 = 50 * 1024 * 1024;

#[derive(Debug, Clone, Serialize)]
pub struct FileData {
    pub path: String,
    pub name: String,
    pub text: String,
    pub encoding: String,
    pub eol: String,
    pub stamp: String,
}

#[derive(Debug, Serialize, PartialEq)]
pub struct Written {
    pub stamp: String,
    pub encoding: String,
}

#[derive(Debug, Serialize)]
pub struct Entry {
    pub path: String,
    pub name: String,
    pub dir: bool,
}

/// Identifies file content, so a save can tell whether another program got there first.
pub fn stamp(bytes: &[u8]) -> String {
    let hash = bytes
        .iter()
        .fold(0xcbf2_9ce4_8422_2325_u64, |hash, byte| (hash ^ u64::from(*byte)).wrapping_mul(0x100_0000_01b3));
    format!("{}:{hash:016x}", bytes.len())
}

fn decode(bytes: &[u8]) -> (String, String) {
    if let Some((encoding, mark)) = Encoding::for_bom(bytes) {
        let (text, _) = encoding.decode_without_bom_handling(&bytes[mark..]);
        let name = if encoding == UTF_8 { "UTF-8 BOM" } else { encoding.name() };
        return (text.into_owned(), name.to_owned());
    }
    if let Ok(text) = std::str::from_utf8(bytes) {
        return (text.to_owned(), "UTF-8".to_owned());
    }
    // Old Persian text files are usually Windows-1256; the detector tells them from other code pages.
    let mut detector = chardetng::EncodingDetector::new();
    detector.feed(bytes, true);
    let encoding = detector.guess(None, false);
    (encoding.decode_without_bom_handling(bytes).0.into_owned(), encoding.name().to_owned())
}

fn encode(text: &str, encoding: &str) -> (Vec<u8>, String) {
    let utf16 = |mark: [u8; 2], bytes: fn(u16) -> [u8; 2]| {
        mark.into_iter().chain(text.encode_utf16().flat_map(bytes)).collect::<Vec<u8>>()
    };
    if encoding == "UTF-8 BOM" {
        return ([&[0xEF, 0xBB, 0xBF], text.as_bytes()].concat(), encoding.to_owned());
    }
    if encoding == UTF_16LE.name() {
        return (utf16([0xFF, 0xFE], u16::to_le_bytes), encoding.to_owned());
    }
    if encoding == UTF_16BE.name() {
        return (utf16([0xFE, 0xFF], u16::to_be_bytes), encoding.to_owned());
    }
    if let Some(found) = Encoding::for_label(encoding.as_bytes()).filter(|found| *found != UTF_8) {
        let (bytes, _, lossy) = found.encode(text);
        if !lossy {
            return (bytes.into_owned(), encoding.to_owned());
        }
        // The old code page cannot hold a character that was added. Never lose text: use UTF-8.
    }
    (text.as_bytes().to_vec(), "UTF-8".to_owned())
}

pub fn read(path: &Path) -> io::Result<FileData> {
    if fs::metadata(path)?.len() > MAX_BYTES {
        return Err(io::Error::other("The file is larger than 50 MB."));
    }
    let bytes = fs::read(path)?;
    if Encoding::for_bom(&bytes).is_none() && bytes.contains(&0) {
        return Err(io::Error::other("This is not a text file."));
    }
    let (text, encoding) = decode(&bytes);
    let crlf = text.matches("\r\n").count();
    let eol = if crlf * 2 > text.matches('\n').count() { "\r\n" } else { "\n" };
    Ok(FileData {
        path: path.to_string_lossy().into_owned(),
        name: path.file_name().unwrap_or(path.as_os_str()).to_string_lossy().into_owned(),
        text: text.replace("\r\n", "\n").replace('\r', "\n"),
        encoding,
        eol: eol.to_owned(),
        stamp: stamp(&bytes),
    })
}

/// `expected` is the stamp from the last read or save; `None` overwrites on purpose.
pub fn write(path: &Path, text: &str, encoding: &str, eol: &str, expected: Option<&str>) -> io::Result<Written> {
    let text = if eol == "\r\n" { text.replace('\n', "\r\n") } else { text.to_owned() };
    let (bytes, encoding) = encode(&text, encoding);
    save::save(path, &bytes, expected)?;
    Ok(Written { stamp: stamp(&bytes), encoding })
}

pub fn file_stamp(path: &Path) -> io::Result<String> {
    fs::read(path).map(|bytes| stamp(&bytes))
}

/// Time and size only: cheap enough to ask every second.
pub fn change_mark(path: &Path) -> io::Result<String> {
    let info = fs::metadata(path)?;
    let time = info.modified()?.duration_since(std::time::UNIX_EPOCH).unwrap_or_default();
    Ok(format!("{}:{}", time.as_nanos(), info.len()))
}

pub fn is_image(path: &Path) -> bool {
    path.extension().is_some_and(|ext| {
        ["png", "jpg", "jpeg", "gif", "webp", "svg", "avif", "bmp"].iter().any(|known| ext.eq_ignore_ascii_case(known))
    })
}

/// Saves a picture in "images" beside the document, never replacing one that is there.
/// Returns the path to write in Markdown.
pub fn save_image(document: &Path, name: &str, bytes: &[u8]) -> io::Result<String> {
    // Only the last part counts, so a name can never point outside the folder.
    let name = Path::new(name).file_name().map(PathBuf::from).filter(|name| is_image(name));
    let name = name.ok_or_else(|| io::Error::other("This is not a picture."))?;
    let folder = document.parent().ok_or_else(|| io::Error::other("The document has no folder."))?.join("images");
    fs::create_dir_all(&folder)?;
    let stem = name.file_stem().unwrap_or_default().to_string_lossy().into_owned();
    let ext = name.extension().unwrap_or_default().to_string_lossy().into_owned();
    for number in 1..10_000 {
        let candidate = if number == 1 { format!("{stem}.{ext}") } else { format!("{stem}-{number}.{ext}") };
        match fs::OpenOptions::new().write(true).create_new(true).open(folder.join(&candidate)) {
            Ok(mut file) => {
                io::Write::write_all(&mut file, bytes)?;
                return Ok(format!("images/{candidate}"));
            }
            Err(error) if error.kind() == io::ErrorKind::AlreadyExists => {}
            Err(error) => return Err(error),
        }
    }
    Err(io::Error::other("Too many pictures share this name."))
}

/// A picture already stored below the document is linked where it is; others are copied.
pub fn import_image(document: &Path, source: &Path) -> io::Result<String> {
    if let Some(inside) = document.parent().and_then(|folder| source.strip_prefix(folder).ok()) {
        if is_image(source) {
            return Ok(inside.to_string_lossy().replace('\\', "/"));
        }
    }
    if fs::metadata(source)?.len() > MAX_BYTES {
        return Err(io::Error::other("The picture is larger than 50 MB."));
    }
    save_image(document, &source.file_name().unwrap_or_default().to_string_lossy(), &fs::read(source)?)
}

pub fn is_markdown(path: &Path) -> bool {
    path.extension().is_some_and(|ext| {
        ["md", "markdown", "mdown", "mkd"].iter().any(|known| ext.eq_ignore_ascii_case(known))
    })
}

/// Markdown files and sub-folders, folders first. Hidden and dependency folders are left out.
pub fn list(path: &Path) -> io::Result<Vec<Entry>> {
    let mut entries: Vec<Entry> = fs::read_dir(path)?
        .flatten()
        .filter_map(|entry| {
            let name = entry.file_name().to_string_lossy().into_owned();
            let dir = entry.path().is_dir();
            let wanted = if dir {
                !name.starts_with('.') && name != "node_modules" && name != "target"
            } else {
                is_markdown(&entry.path())
            };
            wanted.then(|| Entry { path: entry.path().to_string_lossy().into_owned(), name, dir })
        })
        .collect();
    entries.sort_by_key(|entry| (!entry.dir, entry.name.to_lowercase()));
    Ok(entries)
}

#[derive(Debug, Clone, Default, Serialize, Deserialize, PartialEq)]
#[serde(default)]
pub struct Tab {
    pub path: Option<String>,
    pub name: String,
    pub draft: Option<String>,
    pub stamp: String,
    pub encoding: String,
    pub eol: String,
    pub mode: String,
    pub line: f64,
    pub dir: String,
}

#[derive(Debug, Clone, Default, Serialize, Deserialize, PartialEq)]
#[serde(default)]
pub struct Session {
    pub tabs: Vec<Tab>,
    pub active: i64,
    pub folder: Option<String>,
    pub recent: Vec<String>,
    /// Last theme on screen, so the empty window already has the right colour.
    pub theme: String,
    pub material: String,
}

pub fn save_session(path: &Path, session: &Session) -> io::Result<()> {
    if let Some(parent) = path.parent() {
        fs::create_dir_all(parent)?;
    }
    save::save(path, &serde_json::to_vec(session)?, None)
}

/// What a 2.x user would miss after updating. Unknown or damaged files simply give nothing.
#[derive(Debug, Clone, Default, Serialize, Deserialize, PartialEq)]
#[serde(default)]
pub struct OldSettings {
    pub language: String,
    pub theme: Option<String>,
    pub auto_theme: bool,
    pub dark: bool,
    pub recent_files: Vec<String>,
}

/// `data` is the roaming application data folder.
pub fn old_settings(data: &Path) -> Option<OldSettings> {
    let bytes = fs::read(data.join("markdawn/mark-dawn/config/settings.json")).ok()?;
    serde_json::from_slice(&bytes).ok()
}

/// A damaged session is set aside rather than deleted, because it may hold unsaved drafts.
pub fn load_session(path: &Path) -> Option<Session> {
    let bytes = fs::read(path).ok()?;
    serde_json::from_slice(&bytes)
        .map_err(|_| fs::rename(path, path.with_extension("damaged.json")))
        .ok()
}

#[cfg(test)]
mod tests {
    use super::*;

    const MIXED: &str = "# سلام دنیا\nمی\u{200c}نویسم با Markdown و Rust. نسخه 2.2\n";

    #[test]
    fn mixed_text_survives_a_round_trip_byte_for_byte() {
        let dir = tempfile::tempdir().unwrap();
        for (encoding, eol) in [("UTF-8", "\n"), ("UTF-8", "\r\n"), ("UTF-8 BOM", "\r\n"), ("UTF-16LE", "\r\n"), ("UTF-16BE", "\n")] {
            let path = dir.path().join("یادداشت.md");
            write(&path, MIXED, encoding, eol, None).unwrap();
            let before = fs::read(&path).unwrap();
            let file = read(&path).unwrap();
            assert_eq!((file.text.as_str(), file.encoding.as_str(), file.eol.as_str()), (MIXED, encoding, eol));
            write(&path, &file.text, &file.encoding, &file.eol, Some(&file.stamp)).unwrap();
            assert_eq!(fs::read(&path).unwrap(), before);
        }
    }

    #[test]
    fn old_persian_code_page_is_detected_and_upgraded_only_when_needed() {
        let dir = tempfile::tempdir().unwrap();
        let path = dir.path().join("old.md");
        let text = "سلام دنيا، اين يك متن فارسي قديمي است كه با ويندوز نوشته شده است و Markdown دارد.\n";
        fs::write(&path, encoding_rs::WINDOWS_1256.encode(text).0).unwrap();
        let file = read(&path).unwrap();
        assert_eq!((file.text.as_str(), file.encoding.as_str()), (text, "windows-1256"));
        assert_eq!(write(&path, text, &file.encoding, "\n", None).unwrap().encoding, "windows-1256");
        let richer = format!("{text}日本 🙂");
        assert_eq!(write(&path, &richer, &file.encoding, "\n", None).unwrap().encoding, "UTF-8");
        assert_eq!(read(&path).unwrap().text, richer);
    }

    #[test]
    fn saving_refuses_to_overwrite_someone_elses_change() {
        let dir = tempfile::tempdir().unwrap();
        let path = dir.path().join("note.md");
        let first = write(&path, "one", "UTF-8", "\n", None).unwrap();
        let second = write(&path, "two", "UTF-8", "\n", Some(&first.stamp)).unwrap();
        fs::write(&path, "theirs").unwrap();
        assert_eq!(write(&path, "mine", "UTF-8", "\n", Some(&second.stamp)).unwrap_err().to_string(), "conflict");
        assert_eq!(fs::read_to_string(&path).unwrap(), "theirs");
        fs::remove_file(&path).unwrap();
        assert!(write(&path, "mine", "UTF-8", "\n", Some(&second.stamp)).is_err());
        assert_eq!(fs::read_dir(dir.path()).unwrap().count(), 0, "no temporary files left behind");
    }

    #[test]
    fn pictures_never_replace_each_other_or_leave_the_folder() {
        let dir = tempfile::tempdir().unwrap();
        let note = dir.path().join("یادداشت.md");
        assert_eq!(save_image(&note, "a.png", b"1").unwrap(), "images/a.png");
        assert_eq!(save_image(&note, "a.png", b"2").unwrap(), "images/a-2.png");
        assert_eq!(fs::read(dir.path().join("images/a.png")).unwrap(), b"1");
        assert_eq!(save_image(&note, "../../evil.png", b"3").unwrap(), "images/evil.png");
        assert!(save_image(&note, "run.exe", b"4").is_err());
        let inside = dir.path().join("pics/b.jpg");
        fs::create_dir(dir.path().join("pics")).unwrap();
        fs::write(&inside, b"5").unwrap();
        assert_eq!(import_image(&note, &inside).unwrap(), "pics/b.jpg");
        let elsewhere = tempfile::tempdir().unwrap();
        fs::write(elsewhere.path().join("c.png"), b"6").unwrap();
        assert_eq!(import_image(&note, &elsewhere.path().join("c.png")).unwrap(), "images/c.png");
    }

    #[test]
    fn binary_files_are_refused_and_changes_are_noticed() {
        let dir = tempfile::tempdir().unwrap();
        let path = dir.path().join("x.md");
        fs::write(&path, b"\x89PNG\0\0\x01").unwrap();
        assert!(read(&path).is_err());
        let before = change_mark(&path).unwrap();
        fs::write(&path, "longer text now").unwrap();
        assert_ne!(change_mark(&path).unwrap(), before);
    }

    #[test]
    fn settings_of_the_previous_app_are_found() {
        let dir = tempfile::tempdir().unwrap();
        assert_eq!(old_settings(dir.path()), None);
        let folder = dir.path().join("markdawn/mark-dawn/config");
        fs::create_dir_all(&folder).unwrap();
        let old = r#"{"theme":"midnight","language":"persian","auto_theme":false,"dark":true,"recent_files":["C:\\یادداشت.md"],"font_size":14.0,"custom_colors":{"paper":[1,2,3]}}"#;
        fs::write(folder.join("settings.json"), old).unwrap();
        let found = old_settings(dir.path()).unwrap();
        assert_eq!((found.language.as_str(), found.dark, found.auto_theme), ("persian", true, false));
        assert_eq!(found.recent_files, ["C:\\یادداشت.md"]);
    }

    #[test]
    fn folders_show_markdown_only() {
        let dir = tempfile::tempdir().unwrap();
        for folder in ["b", ".git", "node_modules"] {
            fs::create_dir(dir.path().join(folder)).unwrap();
        }
        for file in ["z.MD", "a.markdown", "photo.png"] {
            fs::write(dir.path().join(file), "").unwrap();
        }
        let names: Vec<_> = list(dir.path()).unwrap().into_iter().map(|entry| entry.name).collect();
        assert_eq!(names, ["b", "a.markdown", "z.MD"]);
    }

    #[test]
    fn drafts_come_back_and_damaged_sessions_are_kept() {
        let dir = tempfile::tempdir().unwrap();
        let path = dir.path().join("app/session.json");
        let session = Session { tabs: vec![Tab { draft: Some(MIXED.into()), line: 3.5, ..Tab::default() }], ..Session::default() };
        save_session(&path, &session).unwrap();
        assert_eq!(load_session(&path), Some(session));
        fs::write(&path, "{broken").unwrap();
        assert_eq!(load_session(&path), None);
        assert!(path.with_extension("damaged.json").exists());
    }
}
