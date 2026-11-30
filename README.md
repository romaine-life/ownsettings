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

## Testing

`go test ./...`, on temporary folders.

## Shipping

A library: the `release-module` topic in
[pipeline-templates](https://forgejo.romaine.life/romaine-life/pipeline-templates)' `fleet.json`
tags each merge that changes the code, and every fleet repository whose `go.mod` requires it
gets a take-up. Forgejo pushes it to its public GitHub copy, which `proxy.golang.org` serves to
builds outside CI.
