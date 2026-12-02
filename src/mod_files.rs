//! Asynchronous text files for mods. Writes reject a stale editor snapshot.
use herdr_shell::{HostError, HostObject, HostValue};
use std::collections::{HashMap, hash_map};
use std::io::{Read, Write};
use std::path::Path;
use std::sync::{LazyLock, Mutex};

pub const LIMIT: u64 = 1024 * 1024;
static WRITES: Mutex<()> = Mutex::new(());
type ReadResult = Result<Option<String>, String>;
type PendingReads = HashMap<(Option<String>, String), Vec<async_channel::Sender<ReadResult>>>;
static READS: LazyLock<Mutex<PendingReads>> = LazyLock::new(Mutex::default);

pub fn read(path: &Path) -> ReadResult {
    let open = || {
        if !std::fs::metadata(path)?.is_file() {
            return Err(std::io::Error::other("Not a regular file"));
        }
        let mut options = std::fs::OpenOptions::new();
        options.read(true);
        #[cfg(unix)]
        {
            use std::os::unix::fs::OpenOptionsExt;
            // The path can be replaced with a pipe between metadata and open.
            options.custom_flags(libc::O_NONBLOCK);
        }
        let file = options.open(path)?;
        if !file.metadata()?.is_file() {
            return Err(std::io::Error::other("Not a regular file"));
        }
        Ok(file)
    };
    let file = match open() {
        Ok(f) => f,
        Err(e) if e.kind() == std::io::ErrorKind::NotFound => return Ok(None),
        Err(e) => return Err(e.to_string()),
    };
    let mut text = String::new();
    file.take(LIMIT + 1)
        .read_to_string(&mut text)
        .map_err(|e| e.to_string())?;
    if text.len() as u64 > LIMIT {
        return Err("Text file exceeds 1 MiB".into());
    }
    Ok(Some(text))
}

/// One row of a folder: a name, and whether it is a folder. A link to a folder
/// counts as a folder; a dangling link does not.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Entry {
    pub name: String,
    pub dir: bool,
}

/// A folder's entries, sorted by name.
pub fn list(path: &Path) -> Result<Vec<Entry>, String> {
    let mut entries = Vec::new();
    for entry in std::fs::read_dir(path).map_err(|e| e.to_string())? {
        let entry = entry.map_err(|e| e.to_string())?;
        let kind = entry.file_type();
        let dir = match &kind {
            Ok(kind) if kind.is_dir() => true,
            // A directory link has no directory attribute of its own, and a
            // dangling one has no target: only follow a link that resolves.
            Ok(kind) if kind.is_symlink() => {
                std::fs::metadata(entry.path()).is_ok_and(|m| m.is_dir())
            }
            _ => false,
        };
        entries.push(Entry {
            name: entry.file_name().to_string_lossy().into_owned(),
            dir,
        });
    }
    entries.sort_by(|a, b| a.name.cmp(&b.name));
    Ok(entries)
}

/// Lists off the UI thread: the rows, as `{ name, dir }`.
pub fn list_with(
    list: impl FnOnce() -> Result<Vec<Entry>, String> + Send + 'static,
) -> impl std::future::Future<Output = Result<HostValue, HostError>> + Send {
    let (tx, rx) = async_channel::bounded(1);
    std::thread::spawn(move || {
        let _ = tx.send_blocking(list());
    });
    async move {
        let entries = rx
            .recv()
            .await
            .map_err(|e| HostError::new(e.to_string()))?
            .map_err(HostError::new)?;
        Ok(HostValue::Array(
            entries
                .into_iter()
                .map(|entry| HostObject::new().field("name", entry.name).field("dir", entry.dir).into())
                .collect(),
        ))
    }
}

pub(crate) fn write(path: &Path, text: &str, expected: Option<&str>) -> Result<(), String> {
    let _guard = WRITES.lock().map_err(|e| e.to_string())?;
    if text.len() as u64 > LIMIT {
        return Err("Text file exceeds 1 MiB".into());
    }
    if read(path)?.as_deref() != expected {
        return Err(
            "The file changed outside Herdr. Reload before saving; your draft is still here."
                .into(),
        );
    }
    let parent = path.parent().ok_or("File needs a parent directory")?;
    std::fs::create_dir_all(parent).map_err(|e| e.to_string())?;
    if expected.is_none() {
        let mut f = std::fs::OpenOptions::new()
            .write(true)
            .create_new(true)
            .open(path)
            .map_err(|e| e.to_string())?;
        return f.write_all(text.as_bytes()).map_err(|e| e.to_string());
    }
    // Resolve symlinks so replacing the file does not replace the link itself.
    let target = crate::persist::resolve_target(path).map_err(|e| e.to_string())?;
    let temp = target.with_file_name(format!(
        ".herdr-app-write-{}",
        std::time::SystemTime::now()
            .duration_since(std::time::UNIX_EPOCH)
            .unwrap()
            .as_nanos()
    ));
    let result = (|| {
        let mut f = std::fs::OpenOptions::new()
            .write(true)
            .create_new(true)
            .open(&temp)
            .map_err(|e| e.to_string())?;
        f.set_permissions(
            std::fs::metadata(&target)
                .map_err(|e| e.to_string())?
                .permissions(),
        )
        .map_err(|e| e.to_string())?;
        f.write_all(text.as_bytes()).map_err(|e| e.to_string())?;
        if read(&target)?.as_deref() != expected {
            return Err("The file changed while saving. Reload before saving.".into());
        }
        std::fs::rename(&temp, &target).map_err(|e| e.to_string())
    })();
    let _ = std::fs::remove_file(temp);
    result
}

/// Reads off the UI thread: the text, or null when absent.
pub fn read_with(
    on: Option<String>,
    path: String,
    read: impl FnOnce(Option<&str>, &str) -> ReadResult + Send + 'static,
) -> async_channel::Receiver<ReadResult> {
    let (tx, rx) = async_channel::bounded(1);
    let key = (on, path);
    match READS.lock().unwrap().entry(key.clone()) {
        hash_map::Entry::Occupied(mut entry) => entry.get_mut().push(tx),
        hash_map::Entry::Vacant(entry) => {
            entry.insert(vec![tx]);
            std::thread::spawn(move || {
                let result = read(key.0.as_deref(), &key.1);
                let waiting = READS.lock().unwrap().remove(&key).unwrap_or_default();
                for tx in waiting {
                    let _ = tx.try_send(result.clone());
                }
            });
        }
    }
    rx
}

fn write_in_namespace(path: &Path, text: &str, expected: Option<&str>, distro: Option<&str>) -> Result<(), String> {
    if let Some(guest) = distro.and_then(|d| crate::wsl::guest_path(path, d)) {
        let _guard = WRITES.lock().map_err(|e| e.to_string())?;
        if text.len() as u64 > LIMIT || expected.is_some_and(|s| s.len() as u64 > LIMIT) {
            return Err("Text file exceeds 1 MiB".into());
        }
        crate::wsl::write_text(&guest, text, expected)
    } else {
        write(path, text, expected)
    }
}

pub fn write_text(
    path: String,
    text: String,
    expected: Option<String>,
) -> impl std::future::Future<Output = Result<HostValue, HostError>> + Send {
    let (tx, rx) = async_channel::bounded(1);
    std::thread::spawn(move || {
        // Guest writes must retain POSIX permissions; do not save through UNC.
        let _ = tx.send_blocking(write_in_namespace(Path::new(&path), &text, expected.as_deref(), crate::wsl::active()));
    });
    async move {
        rx.recv()
            .await
            .map_err(|e| HostError::new(e.to_string()))?
            .map_err(HostError::new)?;
        Ok(HostValue::Null)
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn guest_write_paths_preserve_linux_names_and_leave_host_files_native() {
        let host = Path::new(r"C:\Herdr\settings.json");
        let literal = Path::new(r"/home/alice/back\slash.txt");
        assert_eq!(crate::wsl::guest_path(host, "Ubuntu"), None);
        assert_eq!(crate::wsl::guest_path(literal, "Ubuntu").as_deref(), literal.to_str());
    }

    #[test]
    fn creates_updates_and_rejects_stale_text() {
        let root = crate::test_tmp().join(format!(
            "herdr-app-files-{}",
            std::time::SystemTime::now()
                .duration_since(std::time::UNIX_EPOCH)
                .unwrap()
                .as_nanos()
        ));
        let path = root.join(".brain/todo.md");
        assert_eq!(read(&path).unwrap(), None);
        write(&path, "- [ ] Task\n", None).unwrap();
        assert!(write(&path, "overwrite", None).is_err());
        write(&path, "- [x] Task\n", Some("- [ ] Task\n")).unwrap();
        assert!(write(&path, "stale", Some("- [ ] Task\n")).is_err());
        assert_eq!(read(&path).unwrap().unwrap(), "- [x] Task\n");
        std::fs::remove_dir_all(root).unwrap();
    }

    #[test]
    fn lists_a_folder_with_its_names_intact() {
        let root = std::env::temp_dir().join(format!("herdr-app-list-{}", std::process::id()));
        let _ = std::fs::remove_dir_all(&root);
        std::fs::create_dir_all(root.join("中文目录")).unwrap();
        std::fs::write(root.join("b.txt"), "b").unwrap();
        std::fs::write(root.join("测试.txt"), "x").unwrap();
        let entries = list(&root).unwrap();
        assert_eq!(
            entries.iter().map(|e| e.name.as_str()).collect::<Vec<_>>(),
            ["b.txt", "中文目录", "测试.txt"],
            "sorted by name, and a name that is not ASCII is kept as text"
        );
        assert!(entries.iter().find(|e| e.name == "中文目录").unwrap().dir);
        assert!(!entries.iter().find(|e| e.name == "b.txt").unwrap().dir);
        assert!(list(&root.join("missing")).is_err());
        std::fs::remove_dir_all(root).unwrap();
    }

    // A directory link opens as a folder; one that leads nowhere stays a file.
    #[cfg(unix)]
    #[test]
    fn lists_a_directory_link_as_a_folder() {
        let root = std::env::temp_dir().join(format!("herdr-app-links-{}", std::process::id()));
        let _ = std::fs::remove_dir_all(&root);
        std::fs::create_dir_all(root.join("versions/0.1.0")).unwrap();
        std::os::unix::fs::symlink("versions", root.join("current")).unwrap();
        std::os::unix::fs::symlink(root.join("missing"), root.join("dangling")).unwrap();
        let entries = list(&root).unwrap();
        assert!(entries.iter().find(|e| e.name == "current").unwrap().dir);
        assert!(!entries.iter().find(|e| e.name == "dangling").unwrap().dir);
        std::fs::remove_dir_all(root).unwrap();
    }

    // A junction needs no privilege, unlike a directory symlink: this is the part
    // of the link story Windows can be tested on.
    #[cfg(windows)]
    #[test]
    fn lists_a_directory_junction_as_a_folder() {
        let root = std::env::temp_dir().join(format!("herdr-app-junction-{}", std::process::id()));
        let _ = std::fs::remove_dir_all(&root);
        std::fs::create_dir_all(root.join("versions/0.1.0")).unwrap();
        let made = std::process::Command::new("cmd")
            .args(["/C", "mklink", "/J"])
            .arg(root.join("current"))
            .arg(root.join("versions"))
            .output()
            .expect("mklink");
        assert!(made.status.success(), "{}", String::from_utf8_lossy(&made.stdout));
        let entries = list(&root).unwrap();
        assert!(entries.iter().find(|e| e.name == "current").unwrap().dir);
        assert!(entries.iter().find(|e| e.name == "versions").unwrap().dir);
        std::fs::remove_dir_all(root).unwrap();
    }

    #[cfg(unix)]
    #[test]
    fn a_symlink_to_a_fifo_is_rejected_without_waiting_for_a_writer() {
        use std::{ffi::CString, os::unix::{ffi::OsStrExt, fs::symlink}, time::Duration};
        let root = crate::test_tmp().join(format!("herdr-app-preview-fifo-{}", std::process::id()));
        std::fs::create_dir_all(&root).unwrap();
        let fifo = root.join("pipe");
        let path = CString::new(fifo.as_os_str().as_bytes()).unwrap();
        assert_eq!(unsafe { libc::mkfifo(path.as_ptr(), 0o600) }, 0);
        let link = root.join("preview");
        symlink(fifo, &link).unwrap();
        let (tx, rx) = std::sync::mpsc::channel();
        std::thread::spawn(move || { let _ = tx.send(read(&link)); });
        let result = rx.recv_timeout(Duration::from_secs(2));
        std::fs::remove_dir_all(root).unwrap();
        assert_eq!(result.unwrap().unwrap_err(), "Not a regular file");
    }

    #[test]
    fn same_file_reads_share_outstanding_work_only_on_the_same_machine() {
        let (release, blocked) = std::sync::mpsc::channel();
        let path = "duplicate-preview-test".to_string();
        let first = read_with(None, path.clone(), move |_, _| {
            blocked.recv().unwrap();
            Ok(Some("first".into()))
        });
        let second = read_with(None, path.clone(), |_, _| Ok(Some("duplicate".into())));
        let remote = read_with(Some("remote".into()), path.clone(), |_, _| Ok(Some("remote".into())));
        release.send(()).unwrap();
        assert_eq!(first.recv_blocking().unwrap().unwrap().as_deref(), Some("first"));
        assert_eq!(second.recv_blocking().unwrap().unwrap().as_deref(), Some("first"));
        assert_eq!(remote.recv_blocking().unwrap().unwrap().as_deref(), Some("remote"));
        let again = read_with(None, path, |_, _| Ok(Some("new".into())));
        assert_eq!(again.recv_blocking().unwrap().unwrap().as_deref(), Some("new"));
    }
}
