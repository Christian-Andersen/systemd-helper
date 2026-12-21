use std::io::{self, BufWriter, Write};

use anyhow::Result;

fn main() -> Result<()> {
    let stdout = io::stdout().lock();
    let mut out = BufWriter::new(stdout);

    writeln!(out, "Hello, world!")?;
    Ok(())
}
