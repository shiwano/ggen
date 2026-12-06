use std::io::{self, Write};

const LICENSES: &str = concat!(
    "ggen\n====\n\n",
    include_str!("../../LICENSE"),
    "\n\n",
    include_str!("../../licenses/probe-crates.txt"),
);

fn main() {
    let output = match std::env::args().nth(1).as_deref() {
        None => format!("{}\n", ggen_probe::devices()),
        Some("licenses") => LICENSES.to_string(),
        Some(_) => {
            eprintln!("usage: ggen-probe [licenses]");
            std::process::exit(2);
        }
    };
    if let Err(error) = io::stdout().write_all(output.as_bytes())
        && error.kind() != io::ErrorKind::BrokenPipe
    {
        eprintln!("{error}");
        std::process::exit(1);
    }
}
