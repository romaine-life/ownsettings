# ownsettings

Reads a home program's own settings file, `%LOCALAPPDATA%\<program>\settings.toml`: the
top-level TOML settings home-sync's `appSettings` can set on every home PC
([AHT-196](https://openproject.home.romaine.life/wp/AHT-196)). A program registered by its
release's manifest or run by its Claude plugin is given no settings as arguments
([AHT-231](https://openproject.home.romaine.life/wp/AHT-231)), so each reads its own here, over
a built-in default.

- `Read(local, program, into)`: decodes the file into `into`, leaving every field the file
  doesn't set at the default already in it; a missing file changes nothing.
- `File(local, program)`: the file's path; `Local()` is `%LOCALAPPDATA%`.

A Go module and a Rust crate (`rust/`) with the same behavior, taken as
[logline](https://forgejo.romaine.life/romaine-life/logline) is. The Go goes when its last
Go user (event-logs) has converted ([ATT-52](https://openproject.home.romaine.life/wp/ATT-52)).

It was at-home-tools' `ownsettings` package until shared packages got repositories of their own
([AGT-85](https://openproject.home.romaine.life/wp/AGT-85),
[AHT-258](https://openproject.home.romaine.life/wp/AHT-258)).

## Using it

```text
require forgejo.romaine.life/romaine-life/ownsettings v0.1.0
```

```go
import "forgejo.romaine.life/romaine-life/ownsettings"

settings := struct{ Interval int }{Interval: 30}
err := ownsettings.Read(ownsettings.Local(), "event-logs", &settings)
```

**Rust** (`ownsettings`, by git tag), for a struct that is `Serialize` and `Deserialize`:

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

| Go | Rust |
| --- | --- |
| `Read(local, program string, into any) error` | `read(local: &Path, program: &str, into: &mut T) -> Result<(), Error>` |
| `File(local, program string) string` | `file(local: &Path, program: &str) -> PathBuf` |
| `Local() string` | `local() -> PathBuf` |

Both apply the file's top-level keys in its order, each to the field of that name or of that
name in any case (`KEEPGB` sets `keepGB`), and ignore a key no field has. The first key whose
value doesn't fit its field, or the first place the file stops being TOML, ends the read: the
keys before it stand and the error says why. Measured against the Go on 398 files, the values
and whether there was an error agree on all but one: `[[list]]` over a list of strings, where
Go leaves one empty string in the list and Rust leaves the list as it was. The error's wording
differs (both start `toml:`, `open` or `read`).

## Testing

`go test ./...` and `cargo test`, on temporary folders.

## Shipping

A library: the `release-module` topic in
[pipeline-templates](https://forgejo.romaine.life/romaine-life/pipeline-templates)' `fleet.json`
tags each merge that changes the code, and every fleet repository whose `go.mod` requires it
gets a take-up. Forgejo pushes it to its public GitHub copy, which `proxy.golang.org` serves to
builds outside CI.
