//! Safe access to a city directory: the multi-file transaction, with its journal and the recovery
//! of an interrupted transaction on load; the lock file that keeps a second process from opening the
//! directory; and change detection, which compares the size and modification time of every file
//! with what was loaded and hashes the files that differ.
