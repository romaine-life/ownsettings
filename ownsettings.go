// Package ownsettings reads a program's own settings file,
// %LOCALAPPDATA%\<program>\settings.toml: the top-level TOML settings home-sync's
// appSettings can set on every home PC (AHT-196). A program registered by the release's
// manifest or run by its Claude plugin is given no settings as arguments (AHT-231), so
// each reads its own here, over a built-in default that is today's value.
package ownsettings

import (
	"os"
	"path/filepath"

	"github.com/pelletier/go-toml/v2"
)

// File is program's settings file under local, the PC's %LOCALAPPDATA%.
func File(local, program string) string {
	return filepath.Join(local, program, "settings.toml")
}

// Read fills into, a pointer to a struct of defaults, from program's settings file. A
// file that is absent, unreadable or not TOML leaves the defaults, so a hook or a task
// never fails on its settings; the returned error says why, for a log.
func Read(local, program string, into any) error {
	b, err := os.ReadFile(File(local, program))
	if err != nil {
		if os.IsNotExist(err) {
			return nil
		}
		return err
	}
	return toml.Unmarshal(b, into)
}

// Local is this user's %LOCALAPPDATA%.
func Local() string {
	dir, _ := os.UserCacheDir()
	return dir
}
