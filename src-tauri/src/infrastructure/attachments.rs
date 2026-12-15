use std::{
    fs, io,
    path::{Path, PathBuf},
};

use uuid::Uuid;

/// What the user pastes into a chat can be an image that exists only in the clipboard.
/// Saved here so that the agent can open it by path, like any other attachment.
pub struct PastedImages {
    directory: PathBuf,
}

#[derive(Debug, thiserror::Error)]
pub enum PastedImageError {
    #[error("only png, jpg, gif and webp images can be pasted: {0}")]
    UnsupportedType(String),
    #[error("the image is empty")]
    Empty,
    #[error("the image path is not absolute: {0}")]
    RelativePath(String),
    #[error("the image is bigger than {MAX_VIEWED_BYTES} bytes")]
    TooLarge,
    #[error(transparent)]
    Io(#[from] io::Error),
}

const EXTENSIONS: [&str; 5] = ["png", "jpg", "jpeg", "gif", "webp"];
const MAX_VIEWED_BYTES: u64 = 15 * 1024 * 1024;

/// Reads an image to show it in the chat. Only absolute paths to image files, so that the call
/// cannot be used to read anything else.
pub fn read_image(path: &Path) -> Result<Vec<u8>, PastedImageError> {
    let extension = path
        .extension()
        .and_then(|extension| extension.to_str())
        .unwrap_or_default()
        .to_lowercase();
    if !EXTENSIONS.contains(&extension.as_str()) {
        return Err(PastedImageError::UnsupportedType(extension));
    }
    if !path.is_absolute() {
        return Err(PastedImageError::RelativePath(path.display().to_string()));
    }
    if fs::metadata(path)?.len() > MAX_VIEWED_BYTES {
        return Err(PastedImageError::TooLarge);
    }
    Ok(fs::read(path)?)
}

impl PastedImages {
    pub fn new(directory: PathBuf) -> Self {
        Self { directory }
    }

    /// Returns the full path of the saved file.
    pub fn save(&self, extension: &str, bytes: &[u8]) -> Result<PathBuf, PastedImageError> {
        let extension = extension.to_lowercase();
        if !EXTENSIONS.contains(&extension.as_str()) {
            return Err(PastedImageError::UnsupportedType(extension));
        }
        if bytes.is_empty() {
            return Err(PastedImageError::Empty);
        }
        fs::create_dir_all(&self.directory)?;
        let path = self
            .directory
            .join(format!("{}.{extension}", Uuid::new_v4()));
        fs::write(&path, bytes)?;
        Ok(path)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn saves_an_image_under_a_new_name_each_time() {
        let directory = tempfile::tempdir().unwrap();
        let images = PastedImages::new(directory.path().join("pasted"));

        let first = images.save("PNG", b"one").unwrap();
        let second = images.save("png", b"two").unwrap();

        assert_ne!(first, second);
        assert_eq!(first.extension().unwrap(), "png");
        assert_eq!(fs::read(first).unwrap(), b"one");
    }

    #[test]
    fn refuses_what_is_not_an_image_or_is_empty() {
        let directory = tempfile::tempdir().unwrap();
        let images = PastedImages::new(directory.path().to_owned());

        for extension in ["sh", "../png", ""] {
            let saved = images.save(extension, b"x");
            assert!(matches!(saved, Err(PastedImageError::UnsupportedType(_))));
        }
        assert!(matches!(
            images.save("png", b""),
            Err(PastedImageError::Empty)
        ));
    }

    #[test]
    fn reads_only_absolute_paths_to_images() {
        let directory = tempfile::tempdir().unwrap();
        let image = directory.path().join("print.PNG");
        let text = directory.path().join("notes.txt");
        fs::write(&image, b"pixels").unwrap();
        fs::write(&text, b"secret").unwrap();

        assert_eq!(read_image(&image).unwrap(), b"pixels");
        assert!(matches!(
            read_image(&text),
            Err(PastedImageError::UnsupportedType(_))
        ));
        assert!(matches!(
            read_image(Path::new("print.png")),
            Err(PastedImageError::RelativePath(_))
        ));
        assert!(matches!(
            read_image(&directory.path().join("missing.png")),
            Err(PastedImageError::Io(_))
        ));
    }
}
