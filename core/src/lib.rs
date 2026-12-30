//! Core filesystem operations for Cairn.
//!
//! Provides directory listing, recursive walking, and an in-memory filename
//! index with case-insensitive substring search. The same operations are
//! exposed to Android through the JNI functions in [`jni_bridge`].

use std::fs;
use std::io;
use std::path::{Path, PathBuf};
use std::time::SystemTime;

mod jni_bridge;

/// A single filesystem entry.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Entry {
    pub name: String,
    pub path: PathBuf,
    pub is_dir: bool,
    pub size: u64,
    pub modified: Option<SystemTime>,
}

impl Entry {
    fn from_dir_entry(entry: &fs::DirEntry) -> Option<Self> {
        let name = entry.file_name().into_string().ok()?;
        let path = entry.path();
        let metadata = entry.metadata().ok();
        let is_dir = metadata
            .as_ref()
            .map(|m| m.is_dir())
            .unwrap_or_else(|| entry.file_type().map(|t| t.is_dir()).unwrap_or(false));
        let size = metadata
            .as_ref()
            .filter(|m| !m.is_dir())
            .map(|m| m.len())
            .unwrap_or(0);
        let modified = metadata.and_then(|m| m.modified().ok());
        Some(Self {
            name,
            path,
            is_dir,
            size,
            modified,
        })
    }
}

/// Lists the immediate children of `path`.
///
/// Folders come first, then files, each group sorted case-insensitively by
/// name. Symbolic links are reported as files and never followed.
pub fn list_dir(path: &Path) -> io::Result<Vec<Entry>> {
    let mut entries = Vec::new();
    for item in fs::read_dir(path)? {
        let item = item?;
        if let Some(entry) = Entry::from_dir_entry(&item) {
            entries.push(entry);
        }
    }
    sort_entries(&mut entries);
    Ok(entries)
}

/// Recursively lists every descendant of `root`, in the same order as
/// [`list_dir`] at each level. Unreadable subdirectories are skipped.
pub fn walk(root: &Path) -> io::Result<Vec<Entry>> {
    let mut out = Vec::new();
    walk_into(root, &mut out)?;
    Ok(out)
}

fn walk_into(dir: &Path, out: &mut Vec<Entry>) -> io::Result<()> {
    let mut entries = list_dir(dir)?;
    sort_entries(&mut entries);
    for entry in entries {
        let is_real_dir = entry.is_dir;
        out.push(entry.clone());
        if is_real_dir {
            // Ignore permission errors in nested directories.
            let _ = walk_into(&entry.path, out);
        }
    }
    Ok(())
}

fn sort_entries(entries: &mut [Entry]) {
    entries.sort_by(|a, b| {
        b.is_dir
            .cmp(&a.is_dir)
            .then_with(|| a.name.to_lowercase().cmp(&b.name.to_lowercase()))
            .then_with(|| a.name.cmp(&b.name))
    });
}

/// In-memory index over entry filenames supporting substring search.
#[derive(Debug, Default, Clone)]
pub struct FilenameIndex {
    entries: Vec<Entry>,
}

impl FilenameIndex {
    /// Builds an index from an explicit list of entries.
    pub fn from_entries(entries: Vec<Entry>) -> Self {
        Self { entries }
    }

    /// Builds an index by recursively walking `root`.
    pub fn build(root: &Path) -> io::Result<Self> {
        Ok(Self::from_entries(walk(root)?))
    }

    pub fn entries(&self) -> &[Entry] {
        &self.entries
    }

    pub fn len(&self) -> usize {
        self.entries.len()
    }

    pub fn is_empty(&self) -> bool {
        self.entries.is_empty()
    }

    /// Returns every entry whose filename contains `query`, case-insensitively.
    /// An empty query matches all entries.
    pub fn search(&self, query: &str) -> Vec<&Entry> {
        self.search_limited(query, usize::MAX)
    }

    /// Like [`search`](Self::search), but returns at most `limit` results.
    pub fn search_limited(&self, query: &str, limit: usize) -> Vec<&Entry> {
        if limit == 0 {
            return Vec::new();
        }
        let needle = query.to_lowercase();
        self.entries
            .iter()
            .filter(|entry| entry.name.to_lowercase().contains(&needle))
            .take(limit)
            .collect()
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::sync::atomic::{AtomicUsize, Ordering};

    static COUNTER: AtomicUsize = AtomicUsize::new(0);

    struct TempDir(PathBuf);

    impl TempDir {
        fn new(label: &str) -> Self {
            let id = COUNTER.fetch_add(1, Ordering::SeqCst);
            let path = std::env::temp_dir().join(format!(
                "cairn-core-{}-{}-{}",
                label,
                std::process::id(),
                id
            ));
            fs::create_dir_all(&path).unwrap();
            Self(path)
        }
    }

    impl Drop for TempDir {
        fn drop(&mut self) {
            let _ = fs::remove_dir_all(&self.0);
        }
    }

    fn populate(root: &Path) {
        fs::create_dir(root.join("Docs")).unwrap();
        fs::create_dir(root.join("archive")).unwrap();
        fs::create_dir(root.join("archive/nested")).unwrap();
        fs::write(root.join("notes.txt"), b"hello").unwrap();
        fs::write(root.join("Archive.zip"), b"1234567").unwrap();
        fs::write(root.join("archive/nested/report.pdf"), b"pdf").unwrap();
        fs::write(root.join("archive/nested/Notes.md"), b"md").unwrap();
    }

    #[test]
    fn list_dir_sorts_folders_first_and_reports_metadata() {
        let dir = TempDir::new("list");
        populate(&dir.0);

        let entries = list_dir(&dir.0).unwrap();
        let names: Vec<&str> = entries.iter().map(|e| e.name.as_str()).collect();
        assert_eq!(names, ["archive", "Docs", "Archive.zip", "notes.txt"]);

        let archive = &entries[0];
        assert!(archive.is_dir);
        assert_eq!(archive.size, 0);

        let notes = entries.iter().find(|e| e.name == "notes.txt").unwrap();
        assert!(!notes.is_dir);
        assert_eq!(notes.size, 5);
        assert_eq!(notes.path, dir.0.join("notes.txt"));
        assert!(notes.modified.is_some());
    }

    #[test]
    fn list_dir_missing_path_is_error() {
        let dir = TempDir::new("missing");
        let err = list_dir(&dir.0.join("nope")).unwrap_err();
        assert_eq!(err.kind(), io::ErrorKind::NotFound);
    }

    #[test]
    fn walk_visits_all_descendants() {
        let dir = TempDir::new("walk");
        populate(&dir.0);

        let entries = walk(&dir.0).unwrap();
        let mut names: Vec<&str> = entries.iter().map(|e| e.name.as_str()).collect();
        names.sort_unstable();
        assert_eq!(
            names,
            [
                "Archive.zip",
                "Docs",
                "Notes.md",
                "archive",
                "nested",
                "notes.txt",
                "report.pdf"
            ]
        );

        let report = entries.iter().find(|e| e.name == "report.pdf").unwrap();
        assert_eq!(report.path, dir.0.join("archive/nested/report.pdf"));
    }

    #[test]
    fn index_search_matches_substrings_case_insensitively() {
        let dir = TempDir::new("index");
        populate(&dir.0);

        let index = FilenameIndex::build(&dir.0).unwrap();
        assert_eq!(index.len(), 7);
        assert!(!index.is_empty());

        let mut names: Vec<&str> = index
            .search("note")
            .iter()
            .map(|e| e.name.as_str())
            .collect();
        names.sort_unstable();
        assert_eq!(names, ["Notes.md", "notes.txt"]);

        let archive_hits: Vec<&str> = index
            .search("ARCH")
            .iter()
            .map(|e| e.name.as_str())
            .collect();
        assert_eq!(archive_hits, ["archive", "Archive.zip"]);

        assert!(index.search("does-not-exist").is_empty());
    }

    #[test]
    fn index_search_honors_limit_and_empty_query() {
        let dir = TempDir::new("limit");
        populate(&dir.0);

        let index = FilenameIndex::build(&dir.0).unwrap();
        assert_eq!(index.search("").len(), 7);
        assert_eq!(index.search_limited("", 2).len(), 2);
        assert!(index.search_limited("note", 0).is_empty());
    }
}
