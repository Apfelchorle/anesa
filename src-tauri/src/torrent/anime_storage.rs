//! Per-anime folder layout for downloaded torrents.
//!
//! Instead of dropping every torrent flat into the download directory, the UI
//! passes a sanitized anime name and librqbit writes into
//! `<download_dir>/<Anime>/`. Single-video torrents are additionally stored as
//! `Episode <n>.<ext>` so a folder naturally reads `One Piece/Episode 1.mkv`,
//! `Episode 2.mkv`, and so on. Multi-file torrents (season packs, extras)
//! keep their original internal layout to avoid clobbering sibling episodes.
//!
//! The renamed on-disk path is produced by a small custom `TorrentStorage`
//! wrapper so librqbit's own reads/writes, seeding, and deletion still work
//! against the same open file handles.

use std::fs::{File, OpenOptions};
use std::io::IoSlice;
use std::path::{Path, PathBuf};
use std::sync::Mutex;

use anyhow::{anyhow, Context};
use librqbit::storage::filesystem::OurFileExt;
use librqbit::storage::{BoxStorageFactory, StorageFactory, StorageFactoryExt, TorrentStorage};
use librqbit::{ManagedTorrentShared, TorrentMetadata};

const MAX_FOLDER_CHARS: usize = 80;

const VIDEO_EXTENSIONS: &[&str] = &[
    "mkv", "mp4", "webm", "avi", "mov", "m4v", "ts", "m2ts", "flv", "wmv", "ogv", "3gp",
];

const RESERVED_WINDOWS_NAMES: &[&str] = &[
    "CON", "PRN", "AUX", "NUL", "COM1", "COM2", "COM3", "COM4", "COM5", "COM6", "COM7", "COM8",
    "COM9", "LPT1", "LPT2", "LPT3", "LPT4", "LPT5", "LPT6", "LPT7", "LPT8", "LPT9",
];

/// Turn an anime title into a single safe directory component.
///
/// Returns `None` when nothing usable remains; callers then fall back to the
/// legacy flat download directory instead of creating a bogus folder.
pub fn sanitize_folder_name(input: &str) -> Option<String> {
    let cleaned: String = input
        .chars()
        .map(|c| {
            if c.is_control() || matches!(c, '<' | '>' | ':' | '"' | '/' | '\\' | '|' | '?' | '*') {
                ' '
            } else {
                c
            }
        })
        .collect();

    let mut collapsed = String::with_capacity(cleaned.len());
    let mut previous_space = false;
    for c in cleaned.chars() {
        if c.is_whitespace() {
            if !previous_space {
                collapsed.push(' ');
            }
            previous_space = true;
        } else {
            collapsed.push(c);
            previous_space = false;
        }
    }

    let candidate = collapsed
        .trim()
        .trim_start_matches(['.', ' '])
        .trim_end_matches(['.', ' '])
        .trim();
    if candidate.is_empty() || candidate == "." || candidate == ".." {
        return None;
    }

    // Windows refuses names like CON, NUL, COM1 even with an extension.
    let stem = candidate.split('.').next().unwrap_or(candidate);
    if RESERVED_WINDOWS_NAMES.contains(&stem.to_ascii_uppercase().as_str()) {
        return None;
    }

    let limited: String = candidate.chars().take(MAX_FOLDER_CHARS).collect();
    let limited = limited.trim().trim_end_matches(['.', ' ']);
    if limited.is_empty() {
        None
    } else {
        Some(limited.to_string())
    }
}

/// Name a single-video torrent's payload as `Episode <n>.<ext>`.
///
/// Only applies to known video extensions and positive episode numbers; any
/// other payload keeps its original name.
pub fn episode_filename(episode: i64, original: &Path) -> Option<String> {
    if episode <= 0 {
        return None;
    }
    let ext = original.extension()?.to_str()?.to_ascii_lowercase();
    if !VIDEO_EXTENSIONS.contains(&ext.as_str()) {
        return None;
    }
    Some(format!("Episode {episode}.{ext}"))
}

/// Map a torrent-relative path to the path we actually write on disk.
pub fn mapped_relative_name(relative: &Path, episode: i64, single_file: bool) -> PathBuf {
    if single_file {
        if let Some(name) = episode_filename(episode, relative) {
            return PathBuf::from(name);
        }
    }
    relative.to_path_buf()
}

/// Candidate on-disk paths for a torrent file, in lookup order.
///
/// Folder-managed entries use the renamed `Episode <n>` path first, then the
/// original filename inside the folder, then the legacy flat location in the
/// download root. Legacy flat entries only use the download root.
pub fn disk_path_candidates(
    output_folder: &Path,
    relative: &Path,
    episode: i64,
    single_file: bool,
    in_anime_folder: bool,
) -> Vec<PathBuf> {
    let mapped = if in_anime_folder {
        mapped_relative_name(relative, episode, single_file)
    } else {
        relative.to_path_buf()
    };
    let mut candidates = vec![output_folder.join(&mapped)];
    if mapped != relative {
        candidates.push(output_folder.join(relative));
    }
    if in_anime_folder {
        if let Some(base) = output_folder.parent() {
            let flat = base.join(relative);
            if !candidates.contains(&flat) {
                candidates.push(flat);
            }
        }
    }
    candidates
}

/// Remove an anime folder again once deleting a torrent left it empty.
pub fn cleanup_empty_folder(base_dir: &Path, folder: Option<&str>) {
    let Some(folder) = folder else { return };
    let mut components = Path::new(folder).components();
    let Some(std::path::Component::Normal(_)) = components.next() else {
        return;
    };
    if components.next().is_some() {
        return;
    }
    let path = base_dir.join(folder);
    if !path.is_dir() {
        return;
    }
    if let Ok(mut entries) = std::fs::read_dir(&path) {
        if entries.next().is_none() {
            let _ = std::fs::remove_dir(&path);
        }
    }
}

#[derive(Clone)]
pub struct AnimeFolderStorageFactory {
    output_folder: PathBuf,
    episode: i64,
}

impl AnimeFolderStorageFactory {
    pub fn new(output_folder: PathBuf, episode: i64) -> Self {
        Self {
            output_folder,
            episode,
        }
    }

    pub fn into_boxed(self) -> BoxStorageFactory {
        self.boxed()
    }
}

pub struct AnimeFolderStorage {
    output_folder: PathBuf,
    paths: Vec<PathBuf>,
    files: Vec<Option<Mutex<File>>>,
}

impl AnimeFolderStorage {
    fn path_for(&self, file_id: usize, filename: &Path) -> PathBuf {
        self.paths
            .get(file_id)
            .cloned()
            .unwrap_or_else(|| self.output_folder.join(filename))
    }
}

impl StorageFactory for AnimeFolderStorageFactory {
    type Storage = AnimeFolderStorage;

    fn create(
        &self,
        _shared: &ManagedTorrentShared,
        metadata: &TorrentMetadata,
    ) -> anyhow::Result<Self::Storage> {
        let single_file = metadata.file_infos.len() == 1;
        let paths = metadata
            .file_infos
            .iter()
            .map(|info| {
                self.output_folder.join(mapped_relative_name(
                    &info.relative_filename,
                    self.episode,
                    single_file,
                ))
            })
            .collect();
        Ok(AnimeFolderStorage {
            output_folder: self.output_folder.clone(),
            paths,
            files: Vec::new(),
        })
    }

    fn clone_box(&self) -> BoxStorageFactory {
        self.clone().boxed()
    }
}

impl TorrentStorage for AnimeFolderStorage {
    fn init(
        &mut self,
        _shared: &ManagedTorrentShared,
        metadata: &TorrentMetadata,
    ) -> anyhow::Result<()> {
        let mut files = Vec::with_capacity(metadata.file_infos.len());
        for (index, info) in metadata.file_infos.iter().enumerate() {
            if info.attrs.padding {
                files.push(None);
                continue;
            }
            let path = self.path_for(index, &info.relative_filename);
            if let Some(parent) = path.parent() {
                std::fs::create_dir_all(parent)
                    .with_context(|| format!("error creating {parent:?}"))?;
            }
            let file = OpenOptions::new()
                .create(true)
                .truncate(false)
                .read(true)
                .write(true)
                .open(&path)
                .with_context(|| format!("error opening {path:?} in read/write mode"))?;
            files.push(Some(Mutex::new(file)));
        }
        self.files = files;
        Ok(())
    }

    fn pread_exact(&self, file_id: usize, offset: u64, buf: &mut [u8]) -> anyhow::Result<()> {
        let file = self
            .files
            .get(file_id)
            .and_then(|entry| entry.as_ref())
            .context("no such file")?;
        let file = file.lock().map_err(|_| anyhow!("storage lock poisoned"))?;
        file.pread_exact(offset, buf)
    }

    fn pwrite_all(&self, file_id: usize, offset: u64, buf: &[u8]) -> anyhow::Result<()> {
        let file = self
            .files
            .get(file_id)
            .and_then(|entry| entry.as_ref())
            .context("no such file")?;
        let file = file.lock().map_err(|_| anyhow!("storage lock poisoned"))?;
        file.pwrite_all(offset, buf)
    }

    fn pwrite_all_vectored(
        &self,
        file_id: usize,
        offset: u64,
        bufs: [IoSlice<'_>; 2],
    ) -> anyhow::Result<usize> {
        let file = self
            .files
            .get(file_id)
            .and_then(|entry| entry.as_ref())
            .context("no such file")?;
        let file = file.lock().map_err(|_| anyhow!("storage lock poisoned"))?;
        file.pwrite_all_vectored(offset, bufs)
    }

    fn remove_file(&self, file_id: usize, filename: &Path) -> anyhow::Result<()> {
        let path = self.path_for(file_id, filename);
        match std::fs::remove_file(&path) {
            Ok(()) => Ok(()),
            Err(error) if error.kind() == std::io::ErrorKind::NotFound => Ok(()),
            Err(error) => Err(error.into()),
        }
    }

    fn remove_directory_if_empty(&self, path: &Path) -> anyhow::Result<()> {
        let target = if path.as_os_str().is_empty() {
            self.output_folder.clone()
        } else {
            self.output_folder.join(path)
        };
        if !target.is_dir() {
            return Ok(());
        }
        match std::fs::read_dir(&target) {
            Ok(mut entries) => {
                if entries.next().is_none() {
                    let _ = std::fs::remove_dir(&target);
                }
                Ok(())
            }
            Err(error) if error.kind() == std::io::ErrorKind::NotFound => Ok(()),
            Err(error) => Err(error.into()),
        }
    }

    fn ensure_file_length(&self, file_id: usize, length: u64) -> anyhow::Result<()> {
        let file = self
            .files
            .get(file_id)
            .and_then(|entry| entry.as_ref())
            .context("no such file")?;
        let file = file.lock().map_err(|_| anyhow!("storage lock poisoned"))?;
        file.set_len(length)?;
        Ok(())
    }

    fn take(&self) -> anyhow::Result<Box<dyn TorrentStorage>> {
        let mut files = Vec::with_capacity(self.files.len());
        for entry in &self.files {
            match entry {
                Some(file) => {
                    let file = file.lock().map_err(|_| anyhow!("storage lock poisoned"))?;
                    files.push(Some(Mutex::new(file.try_clone()?)));
                }
                None => files.push(None),
            }
        }
        Ok(Box::new(AnimeFolderStorage {
            output_folder: self.output_folder.clone(),
            paths: self.paths.clone(),
            files,
        }))
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn sanitizes_anime_titles() {
        assert_eq!(
            sanitize_folder_name("  One   Piece: Wano/Arc?  "),
            Some("One Piece Wano Arc".into())
        );
        assert_eq!(sanitize_folder_name("..."), None);
        assert_eq!(sanitize_folder_name("CON"), None);
        assert_eq!(sanitize_folder_name(""), None);
        assert_eq!(
            sanitize_folder_name("Made in Abyss"),
            Some("Made in Abyss".into())
        );
    }

    #[test]
    fn strips_path_traversal_and_control_characters() {
        assert_eq!(sanitize_folder_name("../escape"), Some("escape".into()));
        assert_eq!(
            sanitize_folder_name("..\\..\\escape"),
            Some("escape".into())
        );
        assert_eq!(sanitize_folder_name("a\0b"), Some("a b".into()));
        assert_eq!(sanitize_folder_name("a/b\\c"), Some("a b c".into()));
        assert_eq!(
            sanitize_folder_name("/etc/passwd"),
            Some("etc passwd".into())
        );
    }

    #[test]
    fn limits_folder_length() {
        let long = "a".repeat(200);
        assert_eq!(sanitize_folder_name(&long).unwrap().len(), MAX_FOLDER_CHARS);
    }

    #[test]
    fn names_single_video_files_as_episodes() {
        assert_eq!(
            episode_filename(3, Path::new("[Subs] Show - 03 (1080p).MKV")).as_deref(),
            Some("Episode 3.mkv")
        );
        assert_eq!(episode_filename(3, Path::new("readme.txt")), None);
        assert_eq!(episode_filename(0, Path::new("show.mkv")), None);
        assert_eq!(
            mapped_relative_name(Path::new("Show - 01.mp4"), 1, true),
            PathBuf::from("Episode 1.mp4")
        );
        assert_eq!(
            mapped_relative_name(Path::new("Season 1/Show - 01.mp4"), 1, false),
            PathBuf::from("Season 1/Show - 01.mp4")
        );
    }

    #[test]
    fn finds_renamed_original_and_legacy_paths() {
        let output = Path::new("/downloads/Show");
        let rel = Path::new("Show - 01.mkv");
        assert_eq!(
            disk_path_candidates(output, rel, 1, true, true),
            vec![
                PathBuf::from("/downloads/Show/Episode 1.mkv"),
                PathBuf::from("/downloads/Show/Show - 01.mkv"),
                PathBuf::from("/downloads/Show - 01.mkv"),
            ]
        );
        assert_eq!(
            disk_path_candidates(output, rel, 1, true, false),
            vec![PathBuf::from("/downloads/Show/Show - 01.mkv")]
        );
    }

    #[test]
    fn cleans_up_only_empty_anime_folders() {
        let base =
            std::env::temp_dir().join(format!("anesa-folder-cleanup-test-{}", std::process::id()));
        let _ = std::fs::remove_dir_all(&base);
        std::fs::create_dir_all(base.join("Show")).unwrap();
        cleanup_empty_folder(&base, Some("Show"));
        assert!(!base.join("Show").exists());

        // Folders containing files are kept.
        std::fs::create_dir_all(base.join("Keep")).unwrap();
        std::fs::write(base.join("Keep").join("Episode 1.mkv"), b"x").unwrap();
        cleanup_empty_folder(&base, Some("Keep"));
        assert!(base.join("Keep").exists());

        // Nested or parent-directory components are never touched.
        std::fs::create_dir_all(base.join("nested").join("Show")).unwrap();
        cleanup_empty_folder(&base, Some("nested/Show"));
        assert!(base.join("nested").join("Show").exists());
        cleanup_empty_folder(&base, Some("../escape"));
        cleanup_empty_folder(&base, Some(".."));
        assert!(base.exists());
        let _ = std::fs::remove_dir_all(&base);
    }
}
