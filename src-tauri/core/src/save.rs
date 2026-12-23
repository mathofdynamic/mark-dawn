//! Atomic saves: the document on disk is always either the old version or the new one.
use std::{
    fs,
    io::{self, Write},
    path::Path,
};

pub fn save(path: &Path, content: &[u8], expected: Option<&str>) -> io::Result<()> {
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
            Ok(current) if crate::stamp(&current) == expected => {}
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
    io::Error::other("conflict")
}
