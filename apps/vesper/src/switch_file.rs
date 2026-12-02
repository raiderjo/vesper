//! Runtime switches from a plain text file next to `vesper.exe`.
//!
//! Third-party front ends that start `vesper.exe` directly cannot always pass
//! environment variables. `vesper-switches.txt` beside the executable (or the
//! file named by `VESPER_SWITCHES_FILE`) holds one `VESPER_NAME=value` per
//! line; blank lines and lines starting with `#` are ignored. A variable that
//! is already set in the environment keeps its value, so a front end that does
//! pass switches still wins. Only `VESPER_*` names are read.

use std::path::{Path, PathBuf};

/// The file the switches are read from, if one is named or lies beside the
/// executable.
fn path() -> Option<PathBuf> {
    if let Some(named) = std::env::var_os("VESPER_SWITCHES_FILE") {
        return Some(PathBuf::from(named));
    }
    let exe = std::env::current_exe().ok()?;
    Some(exe.parent()?.join("vesper-switches.txt"))
}

/// The `(name, value)` pairs of `text` that a switch file may set.
fn parse(text: &str) -> Vec<(String, String)> {
    text.lines()
        .map(str::trim)
        .filter(|line| !line.is_empty() && !line.starts_with('#'))
        .filter_map(|line| line.split_once('='))
        .map(|(name, value)| (name.trim().to_owned(), value.trim().to_owned()))
        .filter(|(name, _)| {
            name.starts_with("VESPER_")
                && name != "VESPER_SWITCHES_FILE"
                && name.bytes().all(|b| b.is_ascii_uppercase() || b.is_ascii_digit() || b == b'_')
        })
        .collect()
}

/// Reads the switch file and sets every switch it names that the environment
/// does not set yet. Returns the file and the names it set.
///
/// Must run on the main thread before any other thread starts.
pub(crate) fn apply() -> Option<(PathBuf, Vec<String>)> {
    let file = path()?;
    let text = read(&file)?;
    let mut set = Vec::new();
    for (name, value) in parse(&text) {
        if std::env::var_os(&name).is_some() {
            continue;
        }
        // SAFETY: called first thing in `main`, before logging, the title or
        // any worker thread exists, so no other thread reads the environment.
        unsafe { std::env::set_var(&name, &value) };
        set.push(name);
    }
    Some((file, set))
}

fn read(file: &Path) -> Option<String> {
    std::fs::read_to_string(file).ok()
}

#[cfg(test)]
mod tests {
    use super::parse;

    #[test]
    fn reads_only_vesper_switches() {
        let text = "# comment\n\nVESPER_A=1\n  VESPER_B = textures \nOTHER=1\nVESPER_SWITCHES_FILE=x\nVESPER_bad=1\nnoequals\n";
        assert_eq!(
            parse(text),
            vec![("VESPER_A".to_owned(), "1".to_owned()), ("VESPER_B".to_owned(), "textures".to_owned())]
        );
    }
}
