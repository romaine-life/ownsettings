package ownsettings

import (
	"os"
	"path/filepath"
	"testing"
)

type settings struct {
	Share  string `toml:"share"`
	KeepGB int64  `toml:"keepGB"`
}

func TestReadKeepsDefaultsTheFileDoesNotSet(t *testing.T) {
	local := t.TempDir()
	s := settings{Share: "default", KeepGB: 10}
	if err := Read(local, "tool", &s); err != nil || s != (settings{"default", 10}) {
		t.Fatal("no settings file:", s, err)
	}
	file := File(local, "tool")
	if file != filepath.Join(local, "tool", "settings.toml") {
		t.Fatal(file)
	}
	os.MkdirAll(filepath.Dir(file), 0o755)
	// A literal string, as a share reads best in TOML, and as home-sync writes a number.
	os.WriteFile(file, []byte("keepGB = 25\nother = true\n[table]\nshare = 'not top-level'\n"), 0o644)
	if err := Read(local, "tool", &s); err != nil || s != (settings{"default", 25}) {
		t.Fatal("one setting:", s, err)
	}
	os.WriteFile(file, []byte(`share = '\nas\other'`+"\n"), 0o644)
	s = settings{Share: "default", KeepGB: 10}
	if err := Read(local, "tool", &s); err != nil || s != (settings{`\nas\other`, 10}) {
		t.Fatal("a share:", s, err)
	}
	os.WriteFile(file, []byte("share = [\n"), 0o644)
	s = settings{Share: "default", KeepGB: 10}
	if err := Read(local, "tool", &s); err == nil || s != (settings{"default", 10}) {
		t.Fatal("a broken file:", s, err)
	}
}
