//! Tests of the transaction and its recovery, the lock and change detection.

use std::collections::BTreeMap;
use std::io;
use std::path::{Path, PathBuf};
use std::sync::atomic::{AtomicBool, AtomicUsize, Ordering};
use std::sync::{Arc, Mutex};
use std::time::{Duration, SystemTime};

use super::fs::Stat;
use super::*;
use crate::document::{DocumentWriter, ParsedDocument};
use crate::layers::{LAYERS, Layers};

/// A city directory in the system's temporary directory, removed when dropped.
struct TestDir(PathBuf);

impl TestDir {
    fn new(name: &str) -> Self {
        static COUNT: AtomicUsize = AtomicUsize::new(0);
        let path = std::env::temp_dir().join(format!(
            "tenure-directory-{name}-{}-{}",
            std::process::id(),
            COUNT.fetch_add(1, Ordering::Relaxed)
        ));
        let _ = std::fs::remove_dir_all(&path);
        std::fs::create_dir_all(&path).unwrap();
        Self(path)
    }

    fn write(&self, file: &str, bytes: &[u8]) {
        let path = join(&self.0, file);
        std::fs::create_dir_all(path.parent().unwrap()).unwrap();
        std::fs::write(path, bytes).unwrap();
    }

    fn set_modified(&self, file: &str, time: SystemTime) {
        std::fs::File::options()
            .write(true)
            .open(join(&self.0, file))
            .unwrap()
            .set_modified(time)
            .unwrap();
    }

    fn modified(&self, file: &str) -> SystemTime {
        std::fs::metadata(join(&self.0, file))
            .unwrap()
            .modified()
            .unwrap()
    }

    /// Every file under the directory, by relative path, except the lock, the holder file and
    /// the state directory's `.gitignore`, which outlast any save.
    fn contents(&self) -> BTreeMap<String, Vec<u8>> {
        fn walk(dir: &Path, prefix: &str, out: &mut BTreeMap<String, Vec<u8>>) {
            for entry in std::fs::read_dir(dir).unwrap() {
                let entry = entry.unwrap();
                let name = format!("{prefix}{}", entry.file_name().to_string_lossy());
                if entry.file_type().unwrap().is_dir() {
                    walk(&entry.path(), &format!("{name}/"), out);
                } else if ![LOCK_FILE, HOLDER_FILE, GITIGNORE_FILE].contains(&name.as_str()) {
                    out.insert(name, std::fs::read(entry.path()).unwrap());
                }
            }
        }
        let mut out = BTreeMap::new();
        walk(&self.0, "", &mut out);
        out
    }
}

impl Drop for TestDir {
    fn drop(&mut self) {
        let _ = std::fs::remove_dir_all(&self.0);
    }
}

/// What a [`TestFs`] has done and may still do.
struct Faults {
    /// How many more changes to the disk succeed before the machine stops.
    remaining: AtomicUsize,
    /// Whether the machine has stopped, after which every operation fails.
    dead: AtomicBool,
    /// The files read.
    reads: Mutex<Vec<PathBuf>>,
    /// Single operations that fail while the machine goes on: the operation, its path, and how
    /// many matching calls succeed first.
    failures: Mutex<Vec<(&'static str, PathBuf, usize)>>,
}

/// The real file system, which counts reads and stops, as a crash would, after a given number of
/// changes to the disk. A write that stops the machine leaves half its bytes behind.
#[derive(Clone)]
struct TestFs(Arc<Faults>);

impl TestFs {
    fn new(remaining: usize) -> Self {
        Self(Arc::new(Faults {
            remaining: AtomicUsize::new(remaining),
            dead: AtomicBool::new(false),
            reads: Mutex::new(Vec::new()),
            failures: Mutex::new(Vec::new()),
        }))
    }

    /// Makes one call of `op` on `path` fail, after `skip` such calls succeed.
    fn fail(&self, op: &'static str, path: PathBuf, skip: usize) {
        self.0.failures.lock().unwrap().push((op, path, skip));
    }

    /// Fails if a failure set by [`TestFs::fail`] is due.
    fn failure(&self, op: &'static str, path: &Path) -> io::Result<()> {
        let mut failures = self.0.failures.lock().unwrap();
        let Some(index) = failures.iter().position(|(o, p, _)| *o == op && p == path) else {
            return Ok(());
        };
        if failures[index].2 > 0 {
            failures[index].2 -= 1;
            return Ok(());
        }
        failures.remove(index);
        Err(io::Error::other(format!("{op} failed")))
    }

    fn crash_after(&self, remaining: usize) {
        self.0.remaining.store(remaining, Ordering::SeqCst);
    }

    fn reads(&self) -> Vec<PathBuf> {
        std::mem::take(&mut self.0.reads.lock().unwrap())
    }

    fn alive(&self) -> io::Result<()> {
        if self.0.dead.load(Ordering::SeqCst) {
            Err(stopped())
        } else {
            Ok(())
        }
    }

    /// Allows one change to the disk. Otherwise the error says whether the machine stops during
    /// this change, rather than having stopped before it.
    fn step(&self) -> Result<(), bool> {
        if self.0.dead.load(Ordering::SeqCst) {
            return Err(false);
        }
        let remaining = self.0.remaining.load(Ordering::SeqCst);
        if remaining == 0 {
            self.0.dead.store(true, Ordering::SeqCst);
            return Err(true);
        }
        self.0.remaining.store(remaining - 1, Ordering::SeqCst);
        Ok(())
    }

    /// Allows one change to the disk, or fails as the machine stops.
    fn change(&self) -> io::Result<()> {
        self.step().map_err(|_| stopped())
    }
}

fn stopped() -> io::Error {
    io::Error::other("the machine has stopped")
}

impl Fs for TestFs {
    fn stat(&self, path: &Path) -> io::Result<Option<Stat>> {
        self.alive()?;
        self.failure("stat", path)?;
        RealFs.stat(path)
    }

    fn read(&self, path: &Path) -> io::Result<Vec<u8>> {
        self.alive()?;
        self.0.reads.lock().unwrap().push(path.to_path_buf());
        RealFs.read(path)
    }

    fn files(&self, dir: &Path) -> io::Result<Vec<String>> {
        self.alive()?;
        RealFs.files(dir)
    }

    fn write(&self, path: &Path, bytes: &[u8]) -> io::Result<()> {
        match self.step() {
            Ok(()) => RealFs.write(path, bytes),
            Err(during) => {
                if during {
                    // Half of the write reached the disk.
                    let _ = std::fs::write(path, &bytes[..bytes.len() / 2]);
                }
                Err(stopped())
            }
        }
    }

    fn rename(&self, from: &Path, to: &Path) -> io::Result<()> {
        self.change()?;
        RealFs.rename(from, to)
    }

    fn remove(&self, path: &Path) -> io::Result<()> {
        self.change()?;
        RealFs.remove(path)
    }

    fn create_dir_all(&self, path: &Path) -> io::Result<()> {
        self.change()?;
        RealFs.create_dir_all(path)
    }

    fn sync_dir(&self, path: &Path) -> io::Result<()> {
        self.change()?;
        self.failure("sync_dir", path)?;
        RealFs.sync_dir(path)
    }
}

fn files(entries: &[(&str, &str)]) -> BTreeMap<String, Vec<u8>> {
    entries
        .iter()
        .map(|(file, text)| ((*file).to_owned(), text.as_bytes().to_vec()))
        .collect()
}

/// The layer files before the save: one to be replaced, one kept and one removed.
fn old_files() -> BTreeMap<String, Vec<u8>> {
    files(&[
        ("authored/streets.jsonl", "{\"id\":\"high-street\"}\n"),
        ("authored/wells.jsonl", "{\"id\":\"old-well\"}\n"),
        ("generated/hamlets.jsonl", "{\"id\":\"hamlet-g1-0\"}\n"),
    ])
}

/// The layer files the save gives: one replaced, one kept, one new in a new directory.
fn new_files() -> BTreeMap<String, Vec<u8>> {
    files(&[
        (
            "authored/streets.jsonl",
            "{\"id\":\"high-street\"}\n{\"id\":\"low-street\"}\n",
        ),
        ("authored/wells.jsonl", "{\"id\":\"old-well\"}\n"),
        (
            "generated/blocks/market-1.jsonl",
            "{\"id\":\"market-1-g1-0\"}\n",
        ),
    ])
}

fn city_with(name: &str, contents: &BTreeMap<String, Vec<u8>>) -> TestDir {
    let dir = TestDir::new(name);
    for (file, bytes) in contents {
        dir.write(file, bytes);
    }
    dir
}

fn open(dir: &TestDir, fs: &TestFs) -> Result<CityDirectory, DirectoryError> {
    CityDirectory::open_with(&dir.0, None, Box::new(fs.clone()))
}

#[test]
fn a_save_writes_replaces_and_removes_files() {
    let dir = city_with("save", &old_files());
    let kept = dir.modified("authored/wells.jsonl");
    let mut city = CityDirectory::open(&dir.0, None).unwrap();
    assert_eq!(city.recovered(), Recovered::Nothing);
    assert_eq!(city.root(), dir.0);
    assert_eq!(city.load().unwrap(), old_files());

    city.save(&new_files()).unwrap();
    assert_eq!(dir.contents(), new_files());
    assert_eq!(dir.modified("authored/wells.jsonl"), kept);
    assert!(city.check().unwrap().is_empty());

    // Saving the same files again changes nothing.
    city.save(&new_files()).unwrap();
    assert_eq!(dir.contents(), new_files());
    drop(city);

    let mut city = CityDirectory::open(&dir.0, None).unwrap();
    assert_eq!(city.load().unwrap(), new_files());
}

#[test]
fn a_crash_at_any_step_of_a_save_leaves_all_old_or_all_new_files() {
    let (mut undone, mut finished) = (0, 0);
    for step in 0.. {
        let dir = city_with("crash", &old_files());
        let fs = TestFs::new(usize::MAX);
        let mut city = open(&dir, &fs).unwrap();
        city.load().unwrap();
        fs.crash_after(step);
        if city.save(&new_files()).is_ok() {
            assert!(undone > 0 && finished > 0);
            return;
        }
        drop(city);

        let mut city = CityDirectory::open(&dir.0, None).unwrap();
        let contents = dir.contents();
        if contents == old_files() {
            undone += 1;
            assert_ne!(city.recovered(), Recovered::Finished, "step {step}");
        } else {
            finished += 1;
            assert_eq!(contents, new_files(), "step {step}");
            assert_eq!(city.recovered(), Recovered::Finished, "step {step}");
        }
        assert_eq!(city.load().unwrap(), contents);
    }
}

#[test]
fn a_crash_during_recovery_is_recovered_by_the_next_opening() {
    for save_step in 0.. {
        let dir = city_with("recover", &old_files());
        let fs = TestFs::new(usize::MAX);
        let mut city = open(&dir, &fs).unwrap();
        city.load().unwrap();
        fs.crash_after(save_step);
        if city.save(&new_files()).is_ok() {
            return;
        }
        drop(city);

        for recover_step in 0.. {
            if open(&dir, &TestFs::new(recover_step)).is_ok() {
                break;
            }
        }
        let mut city = CityDirectory::open(&dir.0, None).unwrap();
        assert_eq!(city.recovered(), Recovered::Nothing, "step {save_step}");
        let contents = city.load().unwrap();
        assert!(
            contents == old_files() || contents == new_files(),
            "step {save_step}"
        );
        assert_eq!(dir.contents(), contents, "step {save_step}");
    }
}

#[test]
fn a_save_that_fails_after_its_commit_is_finished_by_the_next_check() {
    for step in 0.. {
        let dir = city_with("unfinished", &old_files());
        let fs = TestFs::new(usize::MAX);
        let mut city = open(&dir, &fs).unwrap();
        city.load().unwrap();
        fs.crash_after(step);
        let error = city.save(&new_files()).unwrap_err();
        if !matches!(error, DirectoryError::Unfinished { .. }) {
            continue;
        }
        // The fault passes, as a file held open by another program would be let go.
        let fs = TestFs::new(usize::MAX);
        city.fs = Box::new(fs.clone());
        assert!(city.check().unwrap().is_empty());
        assert_eq!(dir.contents(), new_files());
        return;
    }
}

#[test]
fn a_held_lock_is_refused() {
    let dir = TestDir::new("held");
    let city = CityDirectory::open(&dir.0, Some("http://localhost:4000".to_owned())).unwrap();
    let Err(DirectoryError::Held(Some(holder))) = CityDirectory::open(&dir.0, None) else {
        panic!("a second opening was not refused");
    };
    assert_eq!(holder.pid, std::process::id());
    assert_eq!(holder.server.as_deref(), Some("http://localhost:4000"));
    assert_eq!(
        DirectoryError::Held(Some(holder)).to_string(),
        format!(
            "the city directory is open in process {}, served at http://localhost:4000",
            std::process::id()
        )
    );
    drop(city);
    assert!(!join(&dir.0, HOLDER_FILE).exists());
    CityDirectory::open(&dir.0, None).unwrap();
}

#[test]
fn a_lock_file_left_by_a_process_that_ended_is_taken_over() {
    let dir = TestDir::new("stale");
    dir.write(LOCK_FILE, b"");
    dir.write(HOLDER_FILE, b"{\"pid\":1,\"since\":0}\n");
    let _city = CityDirectory::open(&dir.0, None).unwrap();
    let holder: Holder =
        serde_json::from_slice(&std::fs::read(join(&dir.0, HOLDER_FILE)).unwrap()).unwrap();
    assert_eq!(holder.pid, std::process::id());
    assert_eq!(holder.server, None);
}

#[test]
fn the_state_directory_is_ignored_by_git() {
    let dir = TestDir::new("gitignore");
    let _city = CityDirectory::open(&dir.0, None).unwrap();
    assert_eq!(
        std::fs::read_to_string(join(&dir.0, GITIGNORE_FILE)).unwrap(),
        "*\n"
    );
}

/// A city whose files were last modified an hour ago, opened and loaded through a [`TestFs`].
fn settled_city(name: &str) -> (TestDir, TestFs, CityDirectory) {
    let dir = city_with(name, &old_files());
    let hour_ago = SystemTime::now() - Duration::from_secs(3600);
    for file in old_files().keys() {
        dir.set_modified(file, hour_ago);
    }
    let fs = TestFs::new(usize::MAX);
    let mut city = open(&dir, &fs).unwrap();
    city.load().unwrap();
    fs.reads();
    (dir, fs, city)
}

#[test]
fn unchanged_files_are_not_read() {
    let (_dir, fs, mut city) = settled_city("unchanged");
    assert!(city.check().unwrap().is_empty());
    assert!(fs.reads().is_empty());
}

#[test]
fn a_file_with_a_new_time_and_the_same_contents_is_read_once_and_unchanged() {
    let (dir, fs, mut city) = settled_city("touched");
    dir.set_modified(
        "authored/wells.jsonl",
        SystemTime::now() - Duration::from_secs(60),
    );
    assert!(city.check().unwrap().is_empty());
    assert_eq!(fs.reads(), [join(&dir.0, "authored/wells.jsonl")]);
    assert!(city.check().unwrap().is_empty());
    assert!(fs.reads().is_empty());
}

#[test]
fn a_file_of_another_size_is_modified_without_being_read() {
    let (dir, fs, mut city) = settled_city("resized");
    dir.write("authored/wells.jsonl", b"{\"id\":\"village-well\"}\n");
    let changes = city.check().unwrap();
    assert_eq!(changes.modified, ["authored/wells.jsonl"]);
    assert!(fs.reads().is_empty());
}

#[test]
fn a_file_with_a_new_time_and_new_contents_is_modified() {
    let (dir, _fs, mut city) = settled_city("rewritten");
    dir.write("authored/wells.jsonl", b"{\"id\":\"odd-well\"}\n");
    let changes = city.check().unwrap();
    assert_eq!(changes.modified, ["authored/wells.jsonl"]);
    // The change is reported until the directory is loaded again.
    assert_eq!(city.check().unwrap(), changes);
    city.load().unwrap();
    assert!(city.check().unwrap().is_empty());
}

#[test]
fn a_rewrite_with_the_same_size_and_time_is_detected_while_the_time_is_recent() {
    let dir = city_with("racy", &old_files());
    let mut city = CityDirectory::open(&dir.0, None).unwrap();
    city.load().unwrap();
    let modified = dir.modified("authored/wells.jsonl");
    dir.write("authored/wells.jsonl", b"{\"id\":\"odd-well\"}\n");
    dir.set_modified("authored/wells.jsonl", modified);
    assert_eq!(city.check().unwrap().modified, ["authored/wells.jsonl"]);
}

#[test]
fn a_rewrite_with_the_same_size_and_an_old_time_is_not_detected() {
    let (dir, fs, mut city) = settled_city("disguised");
    let modified = dir.modified("authored/wells.jsonl");
    dir.write("authored/wells.jsonl", b"{\"id\":\"odd-well\"}\n");
    dir.set_modified("authored/wells.jsonl", modified);
    assert!(city.check().unwrap().is_empty());
    assert!(fs.reads().is_empty());
}

#[test]
fn added_and_removed_files_are_reported_and_refuse_a_save() {
    let (dir, _fs, mut city) = settled_city("added");
    dir.write("generated/blocks/market-2.jsonl", b"{}\n");
    dir.write("authored/notes.txt", b"not a layer file\n");
    std::fs::remove_file(join(&dir.0, "generated/hamlets.jsonl")).unwrap();
    let changes = Changes {
        added: vec!["generated/blocks/market-2.jsonl".to_owned()],
        modified: Vec::new(),
        removed: vec!["generated/hamlets.jsonl".to_owned()],
    };
    assert_eq!(city.check().unwrap(), changes);
    assert_eq!(
        city.save(&new_files()),
        Err(DirectoryError::Changed(changes))
    );
    assert_eq!(
        city.save(&new_files()).unwrap_err().to_string(),
        "files changed on disk: generated/blocks/market-2.jsonl (added), \
         generated/hamlets.jsonl (removed)"
    );
    assert_eq!(
        std::fs::read(join(&dir.0, "authored/streets.jsonl")).unwrap(),
        old_files()["authored/streets.jsonl"]
    );
}

#[test]
fn a_save_refuses_a_file_that_is_not_a_layer_file() {
    let dir = TestDir::new("not-layer");
    let mut city = CityDirectory::open(&dir.0, None).unwrap();
    for file in [
        "streets.jsonl",
        "authored/streets.json",
        "authored/a\\b.jsonl",
        "generated/c:streets.jsonl",
        "authored/a/streets.jsonl",
        "other/streets.jsonl",
        "../streets.jsonl",
    ] {
        let error = city.save(&files(&[(file, "{}\n")])).unwrap_err();
        assert_eq!(error, DirectoryError::NotLayerFile(file.to_owned()));
    }
    assert!(dir.contents().is_empty());
}

#[test]
fn a_missing_directory_is_refused() {
    let dir = TestDir::new("missing");
    let error = CityDirectory::open(&dir.0.join("nowhere"), None)
        .err()
        .unwrap();
    assert_eq!(error, DirectoryError::NotADirectory);
}

fn open_with_journal(name: &str, journal: &str) -> DirectoryError {
    let dir = city_with(name, &old_files());
    dir.write(JOURNAL_FILE, journal.as_bytes());
    let error = CityDirectory::open(&dir.0, None).err().unwrap();
    // Nothing was changed.
    let mut expected = old_files();
    expected.insert(JOURNAL_FILE.to_owned(), journal.as_bytes().to_vec());
    assert_eq!(dir.contents(), expected);
    error
}

#[test]
fn a_journal_that_cannot_be_read_is_refused() {
    for journal in [
        "{\"version\":1,\"write\":[",
        "{\"version\":2,\"write\":[],\"remove\":[]}",
        "{\"version\":1,\"write\":[],\"remove\":[\"../outside.jsonl\"]}",
        "{\"version\":1,\"write\":[],\"remove\":[\"authored/a.jsonl\",\"authored/a.jsonl\"]}",
    ] {
        let error = open_with_journal("bad-journal", journal);
        assert!(matches!(error, DirectoryError::Journal(_)), "{error}");
    }
}

#[test]
fn a_journal_whose_files_are_not_there_is_refused() {
    let hash = blake3::hash(b"other").to_hex();
    let missing = format!(
        "{{\"version\":1,\"write\":[{{\"file\":\"authored/roads.jsonl\",\"size\":5,\"hash\":\"{hash}\"}}],\"remove\":[]}}"
    );
    let error = open_with_journal("missing-file", &missing);
    assert!(matches!(error, DirectoryError::Recovery { .. }), "{error}");

    let wrong = format!(
        "{{\"version\":1,\"write\":[{{\"file\":\"authored/wells.jsonl\",\"size\":5,\"hash\":\"{hash}\"}}],\"remove\":[]}}"
    );
    let error = open_with_journal("wrong-file", &wrong);
    assert_eq!(
        error.to_string(),
        "authored/wells.jsonl: the interrupted save cannot be finished: neither the file nor \
         its temporary copy is the one that was saved"
    );
}

#[test]
fn errors_name_the_file() {
    let io = DirectoryError::io("authored/wells.jsonl")(io::Error::other("denied"));
    assert_eq!(io.to_string(), "authored/wells.jsonl: denied");
    for (error, text) in [
        (
            DirectoryError::NotADirectory,
            "the city directory does not exist",
        ),
        (
            DirectoryError::Held(None),
            "the city directory is open in another process",
        ),
        (
            DirectoryError::Journal("bad".to_owned()),
            "the journal of an interrupted save cannot be read: bad",
        ),
        (
            DirectoryError::NotLayerFile("x".to_owned()),
            "x: this is not a layer file",
        ),
        (
            DirectoryError::Changed(Changes {
                added: Vec::new(),
                modified: vec!["authored/a.jsonl".to_owned()],
                removed: Vec::new(),
            }),
            "files changed on disk: authored/a.jsonl (modified)",
        ),
        (
            DirectoryError::Unfinished {
                file: "authored/a.jsonl".to_owned(),
                message: "denied".to_owned(),
            },
            "authored/a.jsonl: the save is committed but this file could not be put in place: \
             denied; it will be finished when the directory is next checked, saved or opened",
        ),
    ] {
        assert_eq!(error.to_string(), text);
    }
}

#[test]
fn a_failure_after_the_commit_leaves_the_save_to_be_finished() {
    let mut old = old_files();
    old.insert("authored/Notes.jsonl".to_owned(), b"{}\n".to_vec());
    let dir = city_with("after-commit", &old);
    let fs = TestFs::new(usize::MAX);
    let mut city = open(&dir, &fs).unwrap();
    assert_eq!(city.load().unwrap(), old);
    fs.fail("sync_dir", join(&dir.0, STATE_DIR), 0);
    let error = city.save(&new_files()).unwrap_err();
    assert_eq!(
        error,
        DirectoryError::Unfinished {
            file: STATE_DIR.to_owned(),
            message: "sync_dir failed".to_owned(),
        }
    );
    assert!(join(&dir.0, JOURNAL_FILE).exists());
    drop(city);

    let mut city = open(&dir, &fs).unwrap();
    assert_eq!(city.recovered(), Recovered::Finished);
    assert_eq!(city.load().unwrap(), new_files());
    assert_eq!(dir.contents(), new_files());
}

#[test]
fn a_file_whose_time_cannot_be_read_after_a_save_is_read_at_the_next_check() {
    let (dir, fs, mut city) = settled_city("unstated");
    // The check before the save reads the time; the record after it cannot.
    fs.fail("stat", join(&dir.0, "authored/streets.jsonl"), 1);
    city.save(&new_files()).unwrap();
    fs.reads();
    assert!(city.check().unwrap().is_empty());
    assert!(fs.reads().contains(&join(&dir.0, "authored/streets.jsonl")));

    let mut newer = new_files();
    newer.insert("authored/streets.jsonl".to_owned(), b"{}\n".to_vec());
    city.save(&newer).unwrap();
    assert_eq!(dir.contents(), newer);
}

#[cfg(unix)]
#[test]
fn a_symbolic_link_to_a_layer_file_is_read_and_replaced_by_a_save() {
    let dir = city_with("link", &old_files());
    dir.write("elsewhere/wells.jsonl", b"{\"id\":\"far-well\"}\n");
    std::fs::remove_file(join(&dir.0, "authored/wells.jsonl")).unwrap();
    std::os::unix::fs::symlink(
        join(&dir.0, "elsewhere/wells.jsonl"),
        join(&dir.0, "authored/wells.jsonl"),
    )
    .unwrap();
    let mut city = CityDirectory::open(&dir.0, None).unwrap();
    let loaded = city.load().unwrap();
    assert_eq!(loaded["authored/wells.jsonl"], b"{\"id\":\"far-well\"}\n");
    assert!(city.check().unwrap().is_empty());

    city.save(&new_files()).unwrap();
    let path = join(&dir.0, "authored/wells.jsonl");
    assert!(!std::fs::symlink_metadata(&path).unwrap().is_symlink());
    assert_eq!(
        std::fs::read(path).unwrap(),
        new_files()["authored/wells.jsonl"]
    );
    assert_eq!(
        std::fs::read(join(&dir.0, "elsewhere/wells.jsonl")).unwrap(),
        b"{\"id\":\"far-well\"}\n"
    );
}

#[cfg(unix)]
#[test]
fn a_file_whose_name_is_not_utf8_is_neither_loaded_nor_reported() {
    use std::os::unix::ffi::OsStrExt;

    let dir = city_with("not-utf8", &old_files());
    let name = std::ffi::OsStr::from_bytes(b"\xff.jsonl");
    std::fs::write(join(&dir.0, "authored").join(name), b"{}\n").unwrap();
    let mut city = CityDirectory::open(&dir.0, None).unwrap();
    assert_eq!(city.load().unwrap(), old_files());
    assert!(city.check().unwrap().is_empty());
}

#[test]
fn a_towns_finishes_are_saved_and_checked_as_any_layer_is() {
    let file = "authored/finishes.jsonl";
    let line = |factor| {
        format!(
            "{{\"id\":\"finish-ochre\",\"status\":\"canon\",\"finish\":\"ochre\",\"factor\":{factor}}}\n"
        )
    };
    let city = |factor| files(&[(file, line(factor).as_str())]);
    let load = |files: BTreeMap<String, Vec<u8>>| {
        Layers::load(&mut ParsedDocument::from_files(files, &LAYERS).unwrap())
    };

    // An edit to the place, whose save stops at each step in turn.
    for step in 0.. {
        let dir = city_with("finishes", &city(250));
        let fs = TestFs::new(usize::MAX);
        let mut directory = open(&dir, &fs).unwrap();
        let mut layers = load(directory.load().unwrap()).unwrap();
        let handle = layers.finishes.handle("finish-ochre").unwrap();
        let (frame, mut row) = layers.finishes.get(handle).unwrap();
        row.factor = 40;
        layers.finishes.set(handle, (frame, row));
        let mut writer = DocumentWriter::new();
        layers.save(&mut writer).unwrap();
        fs.crash_after(step);
        let saved = directory.save(&writer.finish().unwrap()).is_ok();
        drop(directory);

        let mut directory = CityDirectory::open(&dir.0, None).unwrap();
        let contents = directory.load().unwrap();
        assert!(contents == city(40) || (!saved && contents == city(250)));
        if saved {
            // An edit to the file is found, and refuses a save.
            dir.write(file, line(1000).as_bytes());
            assert_eq!(directory.check().unwrap().modified, [file]);
            assert!(matches!(
                directory.save(&city(40)),
                Err(DirectoryError::Changed(_))
            ));
            return;
        }
    }
}
