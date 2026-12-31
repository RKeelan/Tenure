//! One use of every path disallowed by the `clippy.toml` files of `tenure-core`, `tenure-sim` and
//! `tenure-buildings`. `scripts/check-lint-fixture.sh` runs clippy on this crate with each of those
//! files and requires a report for every entry, so that a moved file or a renamed
//! key cannot switch the lints off unnoticed.
//!
//! None of this code is run.

use std::collections::{HashMap, HashSet};
use std::hash::RandomState;
use std::net::ToSocketAddrs;

pub fn hash_tables(_map: HashMap<u8, u8>, _set: HashSet<u8>, _state: RandomState) {}

pub fn f32_functions(x: f32) -> f32 {
    x.sin()
        + x.cos()
        + x.tan()
        + x.asin()
        + x.acos()
        + x.atan()
        + x.atan2(x)
        + x.sinh()
        + x.cosh()
        + x.tanh()
        + x.asinh()
        + x.acosh()
        + x.atanh()
        + x.exp()
        + x.exp2()
        + x.exp_m1()
        + x.ln()
        + x.log(x)
        + x.log2()
        + x.log10()
        + x.ln_1p()
        + x.powf(x)
        + x.powi(2)
        + x.cbrt()
        + x.hypot(x)
        + x.sin_cos().0
}

pub fn f64_functions(x: f64) -> f64 {
    x.sin()
        + x.cos()
        + x.tan()
        + x.asin()
        + x.acos()
        + x.atan()
        + x.atan2(x)
        + x.sinh()
        + x.cosh()
        + x.tanh()
        + x.asinh()
        + x.acosh()
        + x.atanh()
        + x.exp()
        + x.exp2()
        + x.exp_m1()
        + x.ln()
        + x.log(x)
        + x.log2()
        + x.log10()
        + x.ln_1p()
        + x.powf(x)
        + x.powi(2)
        + x.cbrt()
        + x.hypot(x)
        + x.sin_cos().0
}

pub fn file_types(
    _builder: std::fs::DirBuilder,
    _entry: std::fs::DirEntry,
    _file: std::fs::File,
    _times: std::fs::FileTimes,
) {
}

pub fn file_details(
    _file_type: std::fs::FileType,
    _metadata: std::fs::Metadata,
    _options: std::fs::OpenOptions,
    _read_dir: std::fs::ReadDir,
) {
}

pub fn file_functions(path: &str, permissions: std::fs::Permissions) {
    let _ = std::fs::canonicalize(path);
    let _ = std::fs::copy(path, path);
    let _ = std::fs::create_dir(path);
    let _ = std::fs::create_dir_all(path);
    let _ = std::fs::exists(path);
    let _ = std::fs::hard_link(path, path);
    let _ = std::fs::metadata(path);
    let _ = std::fs::read(path);
    let _ = std::fs::read_dir(path);
    let _ = std::fs::read_link(path);
    let _ = std::fs::read_to_string(path);
    let _ = std::fs::remove_dir(path);
    let _ = std::fs::remove_dir_all(path);
    let _ = std::fs::remove_file(path);
    let _ = std::fs::rename(path, path);
    let _ = std::fs::set_permissions(path, permissions);
    let _ = std::fs::symlink_metadata(path);
    let _ = std::fs::write(path, path);
}

pub fn network(
    address: &str,
    _listener: std::net::TcpListener,
    _stream: std::net::TcpStream,
    _socket: std::net::UdpSocket,
) {
    let _ = address.to_socket_addrs();
}

pub fn thread_types(
    _builder: std::thread::Builder,
    _handle: std::thread::JoinHandle<()>,
    _scope: &std::thread::Scope<'_, '_>,
    _scoped_handle: std::thread::ScopedJoinHandle<'_, ()>,
) {
}

pub fn thread_functions() {
    let _ = std::thread::available_parallelism();
    std::thread::park();
    std::thread::park_timeout(std::time::Duration::ZERO);
    std::thread::scope(|_| {});
    std::thread::sleep(std::time::Duration::ZERO);
    std::thread::spawn(|| {});
    std::thread::yield_now();
}

pub fn clocks(_instant: std::time::Instant, _system_time: std::time::SystemTime) {}
