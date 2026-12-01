use std::{
    fs,
    io::{self, Write},
    path::Path,
};

pub fn same_path(first: &Path, second: &Path) -> bool {
    first == second
        || fs::canonicalize(first)
            .ok()
            .zip(fs::canonicalize(second).ok())
            .is_some_and(|(first, second)| first == second)
}

pub fn save(path: &Path, content: &[u8], expected: Option<&[u8]>) -> io::Result<()> {
    // Resolve existing symlinks so saving updates the document they point to.
    let resolved = match fs::canonicalize(path) {
        Ok(path) => path,
        Err(error) if error.kind() == io::ErrorKind::NotFound => {
            if fs::symlink_metadata(path).is_ok() {
                return Err(error);
            }
            path.to_owned()
        }
        Err(error) => return Err(error),
    };
    let directory = resolved
        .parent()
        .filter(|parent| !parent.as_os_str().is_empty())
        .unwrap_or_else(|| Path::new("."));

    let mut staged = tempfile::NamedTempFile::new_in(directory)?;
    staged.write_all(content)?;

    let exists = match fs::metadata(&resolved) {
        Ok(metadata) => {
            let permissions = metadata.permissions();
            if permissions.readonly() {
                return Err(io::Error::new(
                    io::ErrorKind::PermissionDenied,
                    "The destination is read-only.",
                ));
            }
            staged.as_file().set_permissions(permissions)?;
            true
        }
        Err(error) if error.kind() == io::ErrorKind::NotFound => false,
        Err(error) => return Err(error),
    };

    staged.as_file().sync_all()?;
    if let Some(expected) = expected {
        match fs::read(&resolved) {
            Ok(current) if current == expected => {}
            Ok(_) => return Err(external_change()),
            Err(error) if error.kind() == io::ErrorKind::NotFound => {
                return Err(external_change());
            }
            Err(error) => return Err(error),
        }
    }

    if exists {
        replace_existing(staged, &resolved, directory)?;
    } else {
        staged
            .persist_noclobber(&resolved)
            .map_err(|error| error.error)?;
    }
    Ok(())
}

#[cfg(not(windows))]
fn replace_existing(staged: tempfile::NamedTempFile, path: &Path, _: &Path) -> io::Result<()> {
    staged.persist(path).map_err(|error| error.error)?;
    Ok(())
}

#[cfg(windows)]
fn replace_existing(
    staged: tempfile::NamedTempFile,
    path: &Path,
    directory: &Path,
) -> io::Result<()> {
    use std::{os::windows::ffi::OsStrExt, ptr::null};
    use windows_sys::Win32::Storage::FileSystem::ReplaceFileW;

    let staged = staged.into_temp_path();
    let backup_dir = tempfile::Builder::new()
        .prefix(".mark-dawn-save-")
        .tempdir_in(directory)?;
    let backup = backup_dir.path().join("original");
    let wide = |path: &Path| {
        path.as_os_str()
            .encode_wide()
            .chain(Some(0))
            .collect::<Vec<_>>()
    };
    let destination = wide(path);
    let replacement = wide(&staged);
    let backup_path = wide(&backup);

    // These three buffers are NUL-terminated and stay alive until the call returns.
    let replaced = unsafe {
        ReplaceFileW(
            destination.as_ptr(),
            replacement.as_ptr(),
            backup_path.as_ptr(),
            0,
            null(),
            null(),
        )
    };
    if replaced != 0 {
        return Ok(());
    }

    let error = io::Error::last_os_error();
    if backup.exists() && fs::hard_link(&backup, path).is_err() {
        let recovery = backup_dir.keep().join("original");
        return Err(io::Error::new(
            error.kind(),
            format!(
                "{error}. The original is available at {}",
                recovery.display()
            ),
        ));
    }
    Err(error)
}

fn external_change() -> io::Error {
    io::Error::other("The file changed on disk. Use Save As to keep your edits in a new file.")
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn replaces_a_document_without_changing_utf8_bytes() -> io::Result<()> {
        let dir = tempfile::tempdir()?;
        let document = dir.path().join("note.md");
        let edited = "# فارسی\r\nمی\u{200c}نویسم, Markdown.";
        save(&document, b"original", None)?;
        save(&document, edited.as_bytes(), Some(b"original"))?;
        assert_eq!(fs::read(&document)?, edited.as_bytes());
        assert_eq!(fs::read_dir(dir.path())?.count(), 1);
        Ok(())
    }

    #[test]
    fn keeps_external_changes_and_refuses_to_recreate_deleted_documents() -> io::Result<()> {
        let dir = tempfile::tempdir()?;
        let document = dir.path().join("note.md");
        fs::write(&document, b"external")?;
        assert!(save(&document, b"edit", Some(b"original")).is_err());
        assert_eq!(fs::read(&document)?, b"external");
        fs::remove_file(&document)?;
        assert!(save(&document, b"edit", Some(b"original")).is_err());
        assert_eq!(fs::read_dir(dir.path())?.count(), 0);
        Ok(())
    }

    #[cfg(windows)]
    #[test]
    fn keeps_the_original_if_windows_denies_replacement() -> io::Result<()> {
        use std::os::windows::fs::OpenOptionsExt;

        let dir = tempfile::tempdir()?;
        let document = dir.path().join("note.md");
        fs::write(&document, b"original")?;
        let _lock = fs::OpenOptions::new()
            .read(true)
            .share_mode(1) // FILE_SHARE_READ
            .open(&document)?;

        assert!(save(&document, b"edit", Some(b"original")).is_err());
        assert_eq!(fs::read(&document)?, b"original");
        assert_eq!(fs::read_dir(dir.path())?.count(), 1);
        Ok(())
    }

    #[cfg(windows)]
    #[test]
    fn replaces_an_existing_file_without_dropping_its_named_stream() -> io::Result<()> {
        let dir = tempfile::tempdir()?;
        let document = dir.path().join("note.md");
        let stream = dir.path().join("note.md:mark-dawn-test");
        fs::write(&document, b"original")?;
        fs::write(&stream, b"original stream")?;
        save(&document, b"edit", Some(b"original"))?;
        assert_eq!(fs::read(&document)?, b"edit");
        assert_eq!(fs::read(&stream)?, b"original stream");
        assert_eq!(fs::read_dir(dir.path())?.count(), 1);
        Ok(())
    }
}
