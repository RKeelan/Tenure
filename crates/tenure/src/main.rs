//! The command-line program, which exposes every command and query, either against a city
//! directory on disk or against a running server.

fn main() {
    println!("tenure {}", tenure_core::VERSION);
}
