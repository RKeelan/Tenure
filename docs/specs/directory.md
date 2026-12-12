# The city directory

A city is a directory of text files, which agents, editors and git change as well as the game ([Design](../Design.md), "How the two are used"). This document specifies how the program reads and writes that directory safely: the lock that keeps a second process from opening it, the transaction that saves several layer files at once, the recovery of a transaction that was interrupted, and the detection of files changed on disk since they were loaded. [The city document](document.md) specifies the layer files themselves. The code is in `crates/tenure-core/src/directory.rs` and `crates/tenure-core/src/directory/`.

Paths here are relative to the city directory, with `/` between their parts, as `<root>/authored/streets.jsonl` is `authored/streets.jsonl`.

## Files

Besides its layer files, the program keeps these files in a city directory:

```
<root>/
  .tenure/
    .gitignore
    lock
    holder
    journal
    journal.tmp
  <layer file>.tenure-new
```

- `.tenure/` is the state directory. Opening a city directory creates it.
- `.tenure/.gitignore` holds `*`, so git ignores the state directory without the city's own `.gitignore` having to say so. Opening writes it if it is missing.
- `.tenure/lock` is the lock file, and `.tenure/holder` says which process holds the lock.
- `.tenure/journal` is the journal of a committed save that has not been finished, and `.tenure/journal.tmp` is the journal while it is written.
- A layer file's path followed by `.tenure-new`, such as `authored/streets.jsonl.tenure-new`, is the temporary file a save writes the layer file's new contents to. Its name does not end in `.jsonl`, so loading never reads it.

The state directory, its `.gitignore` and the lock file stay once created. The holder file exists while a process has the directory open, and the journals and temporary files only while a save is in progress or after one was interrupted.

### Layer files

A layer file, to the directory, is a file in `authored`, `generated` or `generated/blocks` whose name is UTF-8, ends in `.jsonl`, and contains neither `\` nor `:`, which Windows would read as part of a path. A symbolic link to a file counts as the file. This is the one rule by which loading lists the files, a check compares them, a save writes and removes them, and a journal names them. It takes in every file the city document reads, including one whose name is not an identifier, which the document reports as an error, except a name that is not UTF-8 or has `\` or `:`, which only Linux allows and which the directory leaves alone.

## Opening

Opening a city directory, in order:

- checks that the directory exists;
- creates the state directory and its `.gitignore` if they are missing;
- takes the lock, or fails if another process holds it;
- finishes or undoes an interrupted save, as described under Recovery.

Loading then reads every layer file. For each it records the file's size and modification time, the time just before they were read, and the BLAKE3 hash of its contents. The size and time are read before the contents, so a write between the two leaves a record that the next check does not take as unchanged. Loading again, after files have changed, replaces every record; it is the reload that discards a run in progress.

## The lock

The lock is an exclusive advisory lock that the operating system holds on the open lock file: `flock` on Linux and `LockFileEx` on Windows, through the standard library's `File::try_lock`. It is held until the process closes the file, by closing the city directory or by ending, however it ends. A lock taken through one opening of the file excludes every other opening, in the same process or another, so a process cannot open one city directory twice.

Opening a city directory opens the lock file, creating it if it is missing, and tries to take the lock without waiting.

- If the lock is free, the process writes `.tenure/holder` and holds the lock until the city directory is closed. Closing removes the holder file while the lock is still held, then releases the lock.
- If another opening holds the lock, opening fails at once with what `.tenure/holder` says, so that the second process can say which process holds the directory and direct the developer to its server. If the holder file is missing or cannot be read, as it is for a moment while another process takes the lock, the failure says only that another process holds the directory.

The holder file is one JSON object on a line:

```
{"pid":4120,"since":1796256000,"server":"http://127.0.0.1:4000"}
```

- `pid` is the holder's process identifier.
- `since` is when it took the lock, in whole seconds since the Unix epoch.
- `server` is the address of its server, and is left out when the process is not a server.

The lock file's existence means nothing; only the operating system's lock does. A lock file left behind by a process that ended, with or without its holder file, is not locked, so the next opening takes the lock and overwrites the holder file, and a stale lock never needs clearing by hand. The lock file is never removed, since a process that removed it could leave two processes holding locks on two different files of the same name.

The holder file is written separately from the lock file because on Windows the locked file cannot be read by another process.

## Saving

Saving is given the complete set of layer files, as the city document's writer gives it: each file's path and contents. It refuses a path that is not a layer file. It then checks for changes, as described under Change detection, and refuses with the list of changed files if there are any. A refused save writes nothing.

The save then compares the set with what was loaded:

- a file in the set whose hash differs from the recorded one, or that was not loaded, is written;
- a file in the set with the recorded hash is left alone, so its modification time does not change;
- a layer file that was loaded and is not in the set is removed.

If nothing is to be written or removed, the save is done. Otherwise the writes and removals are one transaction, and afterwards each written file's size, modification time and hash are recorded as if it had been loaded. If the size and time cannot be read then, the save still succeeds, since the files are in place, and the record is left in doubt, so the next check reads the file.

A layer file that is a symbolic link is replaced by a regular file when a save writes it, and the link itself, not the file it points to, is removed when a save removes it. The file it pointed to is left as it was. The game owns the layer files, and a link would let a save change a file outside the city directory.

### The transaction

The transaction's steps, in order:

1. Create the directory of each written file if it is missing.
2. Write each new file's contents to its temporary file, `<file>.tenure-new`, replacing any file there, and flush it to the disk.
3. Flush the directories holding the temporary files, and every directory above them up to the city directory.
4. Write the journal to `.tenure/journal.tmp` and flush it.
5. Rename `.tenure/journal.tmp` to `.tenure/journal`, and flush `.tenure`. The rename is the commit: before it, the transaction has changed no layer file; after it, recovery finishes it.
6. Rename each temporary file over its layer file, in order of path.
7. Remove each removed layer file, in order of path.
8. Flush the directories holding the written and removed files, and every directory above them.
9. Remove `.tenure/journal`.

Flushing a directory makes the names of the files in it durable. On Linux it is an `fsync` of the directory. Windows provides no way to flush a directory through the standard library, and NTFS journals its own changes to directories, so there it does nothing.

A rename replaces the file at its destination on both Linux and Windows. On Windows it fails if another program has the layer file open without allowing it to be deleted; an editor that holds a file open this way stops a save at step 6.

If a step before the commit fails, the save removes the temporary files and the journal's temporary file, so the directory holds its old files, and reports the error. If removing them fails too, recovery removes them later. If any step after the commit fails, including the flush of `.tenure` in step 5, the save removes nothing and reports that it is committed but unfinished, naming the file, and the journal stays. The next check, save or opening of the directory finishes it, as recovery does, and records the files it wrote as saved.

The check before a save and the transaction are not atomic against other writers: a file written by another program in the moment between them is replaced. Git, editors and agents should not change a city directory while a save is in progress.

### The journal

The journal is one JSON object, followed by a line feed:

```
{"version":1,"write":[{"file":"authored/streets.jsonl","size":312,"hash":"8e0c…"}],"remove":["generated/blocks/market-1.jsonl"]}
```

- `version` is the journal's format, 1.
- `write` lists each file the transaction writes, in order of path: its path, its size in bytes and the BLAKE3 hash of its contents in lowercase hexadecimal.
- `remove` lists the path of each file it removes, in order of path.

No path appears twice, every path is a layer file, and no path both is written and removed.

## Recovery

Opening a city directory recovers from an interrupted transaction before anything is loaded. Recovery runs only while the lock is held, so no other process is saving.

If `.tenure/journal` exists, the transaction was committed, and recovery finishes it:

- It reads the journal. A journal that is not valid JSON of the form above, has another version, names a path that is not a layer file, or names a path twice is an error, and the directory is not opened. Nothing is changed.
- It checks every written file: if its temporary file exists, it must have the journal's size and hash; otherwise the layer file itself must have them, having already been renamed into place. If neither holds, the directory is not opened and nothing is changed. This happens only if something other than the program changed the directory after the crash; the developer then decides which files are right and removes the journal.
- It removes every temporary file, `.tenure/journal.tmp` and each file in the three layer directories whose name ends in `.tenure-new`, that the journal does not name.
- It does steps 6 to 9 of the transaction: renames each temporary file that still exists over its layer file, removes each removed layer file that still exists, flushes the directories and removes the journal.

If `.tenure/journal` does not exist, any transaction was interrupted before its commit, and recovery undoes it by removing `.tenure/journal.tmp` and every file in the three layer directories whose name ends in `.tenure-new`. The layer files were not touched.

So whatever step a transaction stopped at, after recovery the directory holds either every old layer file or every new one, and no temporary file or journal. Every step of recovery can be repeated, so a recovery that is itself interrupted is finished by the next opening, with the same result. Opening reports whether it finished a save, undid one, or found nothing to do.

A temporary file that was only partly written, by a crash during step 2, exists only before the commit, and is removed. A temporary file is flushed before the journal is written, so after the commit every temporary file the journal names is complete.

## Change detection

A check compares the directory with what was loaded or saved and reports three lists of layer files, each in order of path:

- added: layer files that exist now and were not loaded;
- modified: layer files whose contents differ from what was loaded;
- removed: layer files that were loaded and no longer exist.

A check is made before every edit, which the server refuses if anything has changed, and at the start of every run, export and assessment. The reload the server then offers is loading again.

For each file that was loaded and still exists, the check reads its size and modification time, having first noted the time:

- If the record is in doubt because its size and time could not be read after a save, the file is read and hashed, as in the last case below.

- If the size differs from the recorded one, the file is modified. It is not read.
- If the size and modification time are both as recorded, and the record is not in doubt, the file is unchanged. It is not read.
- Otherwise the file is read and hashed. If the hash is as recorded, the file is unchanged, and its new modification time and the time noted are recorded in place of the old, so a file whose time changed without its contents changing, as after `touch` or a checkout of identical contents, is read once and not again. If the hash differs, the file is modified, and the record is kept, so it is reported as modified at every check until the directory is loaded again.

A record is in doubt if the file's modification time is less than two seconds before the time noted when it was recorded, or after it. A file written twice within one tick of the file system's clock keeps one modification time, so a file recorded while its time was that recent could have been written again since with the same size and the same time. Two seconds is the tick of the coarsest clock the program expects, FAT's; NTFS and ext4 tick in nanoseconds or hundreds of them. A record in doubt is resolved by reading the file at every check until a check finds the same hash with the time at least two seconds past.

A file whose contents changed but whose size and modification time did not, outside that window, is reported as unchanged. That happens only if something sets the time back deliberately, and finding it would mean hashing every file at every check, which a city with thousands of layer files cannot afford.

Change detection depends on the system's clock and the file system's agreeing. On a local disk they are the same clock. A city directory on a network share whose server's clock runs ahead of the local one leaves records in doubt for longer, which costs reads but not correctness; one whose clock runs behind by more than two seconds can let a quick second write go unnoticed.
