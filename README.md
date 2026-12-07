# ownsettings

Reads a home program's own settings file, `%LOCALAPPDATA%\<program>\settings.toml`: the
top-level TOML settings home-sync's `appSettings` can set on every home PC
([AHT-196](https://openproject.home.romaine.life/wp/AHT-196)). A program registered by its
release's manifest or run by its Claude plugin is given no settings as arguments
([AHT-231](https://openproject.home.romaine.life/wp/AHT-231)), so each reads its own here, over
a built-in default.

- `read(local, program, into)`: decodes the file into `into`, leaving every field the file
  doesn't set at the default already in it; a missing file changes nothing.
- `file(local, program)`: the file's path; `local()` is `%LOCALAPPDATA%`.

It was at-home-tools' `ownsettings` package until shared packages got repositories of their own
([AGT-85](https://openproject.home.romaine.life/wp/AGT-85),
[AHT-258](https://openproject.home.romaine.life/wp/AHT-258)), then a Go module with this Rust crate
beside it until event-logs and claude-transcripts, its last Go users, became Rust
([ORD-118](https://openproject.home.romaine.life/wp/ORD-118)). Its Go releases (up to v0.1.1) keep
their tags.

## Using it

By git tag, for a struct that is `Serialize` and `Deserialize`:

```toml
ownsettings = { git = "https://forgejo.romaine.life/romaine-life/ownsettings", tag = "v0.1.1" }
```

```rust
#[derive(serde::Serialize, serde::Deserialize)]
struct Settings {
    share: String,
    #[serde(rename = "keepGB")]
    keep_gb: i64,
}

let mut settings = Settings { share: r"\\nas.home.romaine.life\event-logs".into(), keep_gb: 10 };
if let Err(err) = ownsettings::read(&ownsettings::local(), "event-logs", &mut settings) {
    log.warn("settings file not read, so the built-in share and size stand", &[("error", &err)]);
}
```

It applies the file's top-level keys in its order, each to the field of that name or of that
name in any case (`KEEPGB` sets `keepGB`), and ignore a key no field has. The first key whose
value doesn't fit its field, or the first place the file stops being TOML, ends the read: the
keys before it stand and the error says why. Measured against the Go module it replaced on 398 files,
the values and whether there was an error agreed on all but one: `[[list]]` over a list of
strings, where Go left one empty string in the list and this leaves the list as it was. The
error's wording differs (each starts `toml:`, `open` or `read`).

## Testing

`cargo test`, on temporary folders.

## Shipping

A library: the `release-module` topic in
[pipeline-templates](https://forgejo.romaine.life/romaine-life/pipeline-templates)' `fleet.json`
tags each merge that changes the code, and programs take it by that git tag.
