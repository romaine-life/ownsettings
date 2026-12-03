//! A home program's own settings file, `%LOCALAPPDATA%\<program>\settings.toml`: the
//! top-level TOML settings home-sync's `appSettings` can set on every home PC (AHT-196),
//! read as the Go package `forgejo.romaine.life/romaine-life/ownsettings` reads them. A
//! program registered by its release's manifest or run by its Claude plugin is given no
//! settings as arguments (AHT-231), so each reads its own here, over a built-in default
//! that is today's value.
//!
//! ```no_run
//! #[derive(serde::Serialize, serde::Deserialize)]
//! struct Settings {
//!     share: String,
//!     #[serde(rename = "keepGB")]
//!     keep_gb: i64,
//! }
//! let mut settings = Settings { share: r"\\nas\event-logs".into(), keep_gb: 10 };
//! if let Err(err) = ownsettings::read(&ownsettings::local(), "event-logs", &mut settings) {
//!     eprintln!("settings file not read: {err}");
//! }
//! ```

use std::fmt;
use std::io;
use std::path::{Path, PathBuf};

use serde::Serialize;
use serde::de::DeserializeOwned;

#[cfg(test)]
mod tests;

/// Why the settings file wasn't read, or not all of it, for a log.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Error(String);

impl fmt::Display for Error {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str(&self.0)
    }
}

impl std::error::Error for Error {}

/// `program`'s settings file under `local`, the PC's `%LOCALAPPDATA%`.
pub fn file(local: &Path, program: &str) -> PathBuf {
    local.join(program).join("settings.toml")
}

/// Fills `into`, a struct holding the defaults, from `program`'s settings file. A file
/// that is absent leaves the defaults and is no error; one that can't be read or isn't
/// TOML leaves them too, so a hook or a task never fails on its settings, and the error
/// says why, for a log.
///
/// As the Go decoder did, the file's top-level keys are applied in the order it gives
/// them, each matched to a field by its serialized name or, failing that, the name in any
/// case (`KEEPGB` sets `keepGB`); a key no field has is ignored. The first key whose
/// value doesn't fit its field, or the first place the file stops being TOML, ends the
/// read: the keys before it stand, the rest don't, and the error says where. A field the
/// defaults don't serialize (an `Option` that is `None`) is matched by its exact name only.
pub fn read<T>(local: &Path, program: &str, into: &mut T) -> Result<(), Error>
where
    T: Serialize + DeserializeOwned,
{
    let path = file(local, program);
    let bytes = match std::fs::read(&path) {
        Ok(bytes) => bytes,
        Err(err) if err.kind() == io::ErrorKind::NotFound => return Ok(()),
        // A folder in its place opens in Go and fails as it's read.
        Err(_) if path.is_dir() => {
            return Err(Error(format!("read {}: {READ_FOLDER}", path.display())));
        }
        Err(err) => return Err(Error(format!("open {}: {}", path.display(), reason(&err)))),
    };
    let text = String::from_utf8_lossy(&bytes);
    // The Go decoder takes a byte-order mark for the start of a key.
    if text.starts_with('\u{feff}') {
        return Err(Error(
            "toml: line 1: a byte-order mark isn't the start of a key".to_string(),
        ));
    }
    let (keys, stop) = parse(&text);
    apply(keys, into)?;
    match stop {
        Some(err) => Err(err),
        None => Ok(()),
    }
}

/// What reading a folder as a file says, in Go's words.
#[cfg(windows)]
const READ_FOLDER: &str = "Incorrect function.";
#[cfg(not(windows))]
const READ_FOLDER: &str = "is a directory";

/// `%LOCALAPPDATA%` on Windows, as Go's `os.UserCacheDir` gives it: empty when it can't
/// be found. On Linux `$XDG_CACHE_HOME` (when absolute) or `~/.cache`, and on macOS
/// `~/Library/Caches`.
pub fn local() -> PathBuf {
    user_cache_dir().unwrap_or_default()
}

#[cfg(windows)]
fn user_cache_dir() -> Option<PathBuf> {
    std::env::var_os("LocalAppData")
        .filter(|dir| !dir.is_empty())
        .map(PathBuf::from)
}

#[cfg(target_os = "macos")]
fn user_cache_dir() -> Option<PathBuf> {
    let home = std::env::var_os("HOME").filter(|dir| !dir.is_empty())?;
    Some(PathBuf::from(home).join("Library").join("Caches"))
}

#[cfg(all(unix, not(target_os = "macos")))]
fn user_cache_dir() -> Option<PathBuf> {
    match std::env::var_os("XDG_CACHE_HOME").filter(|dir| !dir.is_empty()) {
        Some(dir) if Path::new(&dir).is_absolute() => Some(PathBuf::from(dir)),
        Some(_) => None,
        None => {
            let home = std::env::var_os("HOME").filter(|dir| !dir.is_empty())?;
            Some(PathBuf::from(home).join(".cache"))
        }
    }
}

/// The file's top-level keys, in order, up to the first place it stops being TOML, and
/// that error. A document that fails is read again a line shorter until it parses, so
/// the keys whose lines end before the fault stand, as they did when the Go decoder
/// applied each one as it read it.
fn parse(text: &str) -> (toml::Table, Option<Error>) {
    let first = match text.parse::<toml::Table>() {
        Ok(table) => return (table, None),
        Err(err) => err,
    };
    let fault_line = first.span().map_or(0, |span| {
        text[..span.start.min(text.len())].matches('\n').count()
    });
    let error = Error(format!(
        "toml: line {}: {}",
        fault_line + 1,
        first.message().trim().replace('\n', ", ")
    ));
    // The lines before the fault's, shortened until they parse.
    let starts: Vec<usize> = std::iter::once(0)
        .chain(text.match_indices('\n').map(|(i, _)| i + 1))
        .collect();
    for line in (0..=fault_line.min(starts.len() - 1)).rev() {
        if let Ok(table) = text[..starts[line]].parse::<toml::Table>() {
            return (table, Some(error));
        }
    }
    (toml::Table::new(), Some(error))
}

/// Applies `keys` to `into` one at a time, stopping at the first that doesn't fit.
fn apply<T>(keys: toml::Table, into: &mut T) -> Result<(), Error>
where
    T: Serialize + DeserializeOwned,
{
    if keys.is_empty() {
        return Ok(());
    }
    let mut current = toml::Table::try_from(&*into).map_err(|err| {
        Error(format!(
            "toml: the defaults can't be written as TOML: {err}"
        ))
    })?;
    for (key, value) in keys {
        let field = field_for(&current, &key).unwrap_or(key);
        let kind = value.type_str();
        let given = value.clone();
        merge(&mut current, field.clone(), value);
        match current.clone().try_into::<T>() {
            // The toml crate reads a date into a string field; the Go decoder refused it.
            Ok(filled)
                if date_into_text(
                    &given,
                    toml::Table::try_from(&filled)
                        .ok()
                        .and_then(|t| t.get(&field).cloned())
                        .as_ref(),
                ) =>
            {
                return Err(Error(format!(
                    "toml: cannot decode TOML datetime into {field} of type string"
                )));
            }
            Ok(filled) => *into = filled,
            Err(err) => {
                return Err(Error(format!(
                    "toml: cannot decode TOML {kind} into {field}: {}",
                    err.message().trim().replace('\n', ", ")
                )));
            }
        }
    }
    Ok(())
}

/// Whether a date the file gives landed in a field that holds text, anywhere inside it.
fn date_into_text(given: &toml::Value, stored: Option<&toml::Value>) -> bool {
    match (given, stored) {
        (toml::Value::Datetime(_), Some(toml::Value::String(_))) => true,
        (toml::Value::Table(keys), Some(toml::Value::Table(fields))) => {
            keys.iter().any(|(key, value)| {
                let field = field_for(fields, key).unwrap_or_else(|| key.clone());
                date_into_text(value, fields.get(&field))
            })
        }
        (toml::Value::Array(items), Some(toml::Value::Array(stored))) => items
            .iter()
            .zip(stored)
            .any(|(item, stored)| date_into_text(item, Some(stored))),
        _ => false,
    }
}

/// Sets `field` to `value`. A table over a table the defaults hold (a nested struct) sets
/// only the keys it names, as the Go decoder filled a struct already holding defaults.
fn merge(fields: &mut toml::Table, field: String, value: toml::Value) {
    match (fields.get_mut(&field), value) {
        (Some(toml::Value::Table(inner)), toml::Value::Table(keys)) => {
            for (key, value) in keys {
                let name = field_for(inner, &key).unwrap_or(key);
                merge(inner, name, value);
            }
        }
        (_, value) => {
            fields.insert(field, value);
        }
    }
}

/// The field a file's key sets: the one of that name, or of that name in any case.
fn field_for(fields: &toml::Table, key: &str) -> Option<String> {
    if fields.contains_key(key) {
        return Some(key.to_string());
    }
    let lower = key.to_lowercase();
    fields
        .keys()
        .find(|field| field.to_lowercase() == lower)
        .cloned()
}

/// The system's reason for an error as Go words it: the message without Rust's
/// "(os error N)".
fn reason(err: &io::Error) -> String {
    let text = err.to_string();
    match err.raw_os_error() {
        Some(code) => text
            .strip_suffix(&format!(" (os error {code})"))
            .unwrap_or(&text)
            .to_string(),
        None => text,
    }
}
