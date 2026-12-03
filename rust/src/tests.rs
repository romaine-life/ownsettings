//! The Go package's test carried over, and the behaviour the Go decoder had that the
//! crate keeps: keys applied in order up to the first fault, and names in any case.

use super::*;
use serde::Deserialize;

#[derive(Serialize, Deserialize, Debug, Clone, PartialEq)]
struct Settings {
    share: String,
    #[serde(rename = "keepGB")]
    keep_gb: i64,
}

fn defaults() -> Settings {
    Settings {
        share: "default".into(),
        keep_gb: 10,
    }
}

fn settings(share: &str, keep_gb: i64) -> Settings {
    Settings {
        share: share.into(),
        keep_gb,
    }
}

fn read_doc(doc: &str) -> (Settings, Result<(), Error>) {
    let local = tempfile::tempdir().unwrap();
    let path = file(local.path(), "tool");
    std::fs::create_dir_all(path.parent().unwrap()).unwrap();
    std::fs::write(&path, doc).unwrap();
    let mut s = defaults();
    let result = read(local.path(), "tool", &mut s);
    (s, result)
}

#[test]
fn read_keeps_defaults_the_file_does_not_set() {
    let local = tempfile::tempdir().unwrap();
    let mut s = defaults();
    assert_eq!(
        read(local.path(), "tool", &mut s),
        Ok(()),
        "no settings file"
    );
    assert_eq!(s, defaults());
    let path = file(local.path(), "tool");
    assert_eq!(path, local.path().join("tool").join("settings.toml"));
    std::fs::create_dir_all(path.parent().unwrap()).unwrap();
    // A literal string, as a share reads best in TOML, and as home-sync writes a number.
    std::fs::write(
        &path,
        "keepGB = 25\nother = true\n[table]\nshare = 'not top-level'\n",
    )
    .unwrap();
    assert_eq!(read(local.path(), "tool", &mut s), Ok(()), "one setting");
    assert_eq!(s, settings("default", 25));
    std::fs::write(&path, "share = '\\nas\\other'\n").unwrap();
    let mut s = defaults();
    assert_eq!(read(local.path(), "tool", &mut s), Ok(()), "a share");
    assert_eq!(s, settings(r"\nas\other", 10));
    std::fs::write(&path, "share = [\n").unwrap();
    let mut s = defaults();
    assert!(read(local.path(), "tool", &mut s).is_err(), "a broken file");
    assert_eq!(s, defaults());
}

#[test]
fn keys_before_a_fault_stand() {
    for (doc, want) in [
        ("keepGB = 25\nshare = [\n", settings("default", 25)),
        ("keepGB = 25\nshare = 5\n", settings("default", 25)),
        ("share = 5\nkeepGB = 25\n", settings("default", 10)),
        ("keepGB = 25\nkeepGB = 26\n", settings("default", 25)),
        ("share = 'a'\n[share]\n", settings("a", 10)),
        ("keepGB = 25 # c\nshare='x' junk\n", settings("default", 25)),
        ("keepGB = 25.0\n", settings("default", 10)),
        ("keepGB = '25'\n", settings("default", 10)),
    ] {
        let (s, result) = read_doc(doc);
        assert!(result.is_err(), "{doc:?} read without an error");
        assert_eq!(s, want, "{doc:?}");
    }
}

#[test]
fn names_match_in_any_case_and_the_last_wins() {
    for (doc, want) in [
        ("KEEPGB = 25\nShare = 'x'\n", settings("x", 25)),
        ("keepgb = 25\nkeepGB = 26\n", settings("default", 26)),
        ("Share = 'x'\nnested = { share = 'y' }\n", settings("x", 10)),
    ] {
        let (s, result) = read_doc(doc);
        assert_eq!(result, Ok(()), "{doc:?}");
        assert_eq!(s, want, "{doc:?}");
    }
}

#[test]
fn a_nested_table_keeps_the_defaults_it_does_not_name() {
    #[derive(Serialize, Deserialize, Debug, PartialEq)]
    struct Inner {
        a: i64,
        b: i64,
    }
    #[derive(Serialize, Deserialize, Debug, PartialEq)]
    struct Outer {
        inner: Inner,
    }
    let local = tempfile::tempdir().unwrap();
    let path = file(local.path(), "tool");
    std::fs::create_dir_all(path.parent().unwrap()).unwrap();
    std::fs::write(&path, "[Inner]\nB = 5\n").unwrap();
    let mut o = Outer {
        inner: Inner { a: 1, b: 2 },
    };
    assert_eq!(read(local.path(), "tool", &mut o), Ok(()));
    assert_eq!(o.inner, Inner { a: 1, b: 5 });
}

#[test]
fn an_unreadable_file_says_why() {
    let local = tempfile::tempdir().unwrap();
    // A folder where the file should be can't be read as one.
    std::fs::create_dir_all(file(local.path(), "tool")).unwrap();
    let mut s = defaults();
    let err = read(local.path(), "tool", &mut s).unwrap_err().to_string();
    assert!(err.starts_with("read "), "{err}");
    assert!(!err.contains("os error"), "{err}");
    assert_eq!(s, defaults());
}

#[cfg(windows)]
#[test]
fn local_is_local_app_data() {
    assert_eq!(
        local(),
        PathBuf::from(std::env::var_os("LocalAppData").unwrap())
    );
}

// The Go decoder refused these; the toml crate alone would take them.
#[test]
fn a_byte_order_mark_and_a_date_for_text_are_refused() {
    for doc in [
        "\u{feff}share = 'bom'\n",
        "share = 2026-11-02T23:14:00Z\n",
        "share = 07:32:00\n",
    ] {
        let (s, result) = read_doc(doc);
        assert!(result.is_err(), "{doc:?} read without an error");
        assert_eq!(s, defaults(), "{doc:?}");
    }
}
