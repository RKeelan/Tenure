//! Export the French market town for the client.

use std::{env, error::Error, fs::File, io};
use tenure_gen::reference_town::french;

fn main() -> Result<(), Box<dyn Error>> {
    let path = env::args_os()
        .nth(1)
        .ok_or("expected a landmark catalogue")?;
    let landmarks = serde_json::from_reader(File::open(path)?)?;
    serde_json::to_writer(io::stdout().lock(), &french::export(&landmarks)?)?;
    Ok(())
}
