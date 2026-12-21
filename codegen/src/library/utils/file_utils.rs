use anyhow::Context;
use std::fs;
use std::io::Write;
use std::path::{Path, PathBuf};

// Replacing a file lets existing compiler mappings keep reading the old contents on Windows.
fn replace_file(path: &Path, contents: &[u8]) -> anyhow::Result<()> {
    let dir = path.parent().context("missing output directory")?;
    let mut temp = tempfile::NamedTempFile::new_in(dir)?;
    temp.write_all(contents)?;
    if path.try_exists()? {
        temp.as_file()
            .set_permissions(path.metadata()?.permissions())?;
    }
    persist_output(temp, path)
}

pub(crate) fn persist_output(temp: tempfile::NamedTempFile, path: &Path) -> anyhow::Result<()> {
    // Rust's Windows rename supports replacing an open destination. MoveFileExW in
    // tempfile 3.7 rejects that case even when the reader allows delete sharing.
    let source = temp.into_temp_path().keep()?;
    if let Err(error) = fs::rename(&source, path) {
        let _ = fs::remove_file(&source);
        return Err(error).with_context(|| format!("cannot replace {}", path.display()));
    }
    Ok(())
}

pub(crate) fn temp_change_file(path: PathBuf, contents: &str) -> anyhow::Result<TempChangeFile> {
    let path = if path.is_symlink() {
        path.canonicalize()?
    } else {
        path
    };
    let original = match fs::read(&path) {
        Ok(bytes) => Some(bytes),
        Err(error) if error.kind() == std::io::ErrorKind::NotFound => None,
        Err(error) => return Err(error.into()),
    };
    replace_file(&path, contents.as_bytes())?;
    Ok(TempChangeFile {
        path,
        original,
        active: true,
    })
}

pub(crate) struct TempChangeFile {
    path: PathBuf,
    original: Option<Vec<u8>>,
    active: bool,
}

impl TempChangeFile {
    pub(crate) fn restore(mut self) -> anyhow::Result<()> {
        self.restore_inner()
    }

    fn restore_inner(&mut self) -> anyhow::Result<()> {
        if !self.active {
            return Ok(());
        }
        if let Some(bytes) = &self.original {
            replace_file(&self.path, bytes)?;
        } else {
            fs::remove_file(&self.path)
                .with_context(|| format!("cannot remove {}", self.path.display()))?;
        }
        self.active = false;
        Ok(())
    }
}

impl Drop for TempChangeFile {
    fn drop(&mut self) {
        if let Err(error) = self.restore_inner() {
            log::error!("cannot restore {}: {error:#}", self.path.display());
        }
    }
}

pub fn create_dir_all_and_write<P: AsRef<Path>, C: AsRef<[u8]>>(
    path: P,
    contents: C,
) -> anyhow::Result<()> {
    fn inner(path: &Path, contents: &[u8]) -> anyhow::Result<()> {
        if let Some(dir) = path.parent() {
            fs::create_dir_all(dir)?;
        }
        #[cfg(windows)]
        if path.try_exists()? && !path.is_symlink() {
            return replace_file(path, contents);
        }
        fs::write(path, contents).with_context(|| format!("cannot write {}", path.display()))
    }
    inner(path.as_ref(), contents.as_ref())
}

#[cfg(test)]
mod tests {
    use crate::utils::file_utils::{create_dir_all_and_write, temp_change_file};
    use std::fs;

    /// Restores an existing file after the temporary change is dropped.
    #[test]
    fn test_temp_change_file_when_file_already_exists() -> anyhow::Result<()> {
        let dir = tempfile::tempdir()?;
        let path = dir.path().join("hello.txt");

        fs::write(&path, "a")?;

        assert_eq!(fs::read_to_string(&path)?, "a");

        let change = temp_change_file(path.to_owned(), "ab")?;

        assert_eq!(fs::read_to_string(&path)?, "ab");

        drop(change);

        assert_eq!(fs::read_to_string(&path)?, "a");

        drop(dir);
        Ok(())
    }

    /// Removes a newly created file after the temporary change is dropped.
    #[test]
    fn test_temp_change_file_when_file_not_exist() -> anyhow::Result<()> {
        let dir = tempfile::tempdir()?;
        let path = dir.path().join("hello.txt");

        assert!(!path.exists());

        let change = temp_change_file(path.to_owned(), "b")?;

        assert_eq!(fs::read_to_string(&path)?, "b");

        change.restore()?;

        assert!(!path.exists());

        drop(dir);
        Ok(())
    }

    #[test]
    fn temporary_change_keeps_open_readers_on_the_original_file() -> anyhow::Result<()> {
        use std::io::Read;
        let dir = tempfile::tempdir()?;
        let path = dir.path().join("bindings.rs");
        fs::write(&path, "original")?;
        let mut reader = fs::File::open(&path)?;
        let change = temp_change_file(path.clone(), "replacement")?;
        let mut original = String::new();
        reader.read_to_string(&mut original)?;
        assert_eq!(original, "original");
        assert_eq!(fs::read_to_string(&path)?, "replacement");
        change.restore()?;
        assert_eq!(fs::read_to_string(path)?, original);
        Ok(())
    }

    /// Creates missing parent directories and writes the requested bytes.
    #[test]
    fn test_create_dir_all_and_write_creates_parents_and_overwrites() -> anyhow::Result<()> {
        let dir = tempfile::tempdir()?;
        let path = dir.path().join("deep/nested/file.bin");

        create_dir_all_and_write(&path, [0_u8, 1, 2])?;

        assert_eq!(fs::read(&path)?, [0, 1, 2]);

        create_dir_all_and_write(&path, b"replacement")?;

        assert_eq!(fs::read(&path)?, b"replacement");
        Ok(())
    }
}
