// Package advisories reads the advisories of Halogen and of the plugin
// directory, which halogen:doctor --advisories checks the installed versions
// against.
package advisories

import (
	"context"
	"fmt"
	"slices"

	"github.com/BurntSushi/toml"
	"go.laravel.com/httpclient"
	"golang.org/x/mod/semver"

	"halogenhq.dev/halogen/internal/doctor"
)

// URL is the directory's file on its index's default branch, where an
// advisory is published by merging it.
const URL = "https://raw.githubusercontent.com/halogenhq/plugins/main/advisories.toml"

const language = "go"

// Advisories are the directory's advisories, its advisories.toml.
type Advisories struct {
	Entries []entry `toml:"advisory"`
}

type entry struct {
	ID        string   `toml:"id"`
	Plugin    string   `toml:"plugin"`
	Summary   string   `toml:"summary"`
	Severity  string   `toml:"severity"`
	URL       string   `toml:"url"`
	Languages []string `toml:"languages"`
	Affected  []span   `toml:"affected"`
}

// Versions from introduced, or the first one, up to fixed, the first that fixes it, as OSV's ranges.
type span struct {
	Introduced string `toml:"introduced"`
	Fixed      string `toml:"fixed"`
}

func (s span) holds(version string) bool {
	return (s.Introduced == "" || semver.Compare(version, "v"+s.Introduced) >= 0) &&
		(s.Fixed == "" || semver.Compare(version, "v"+s.Fixed) < 0)
}

// Fetch reads the advisories from the directory's index.
func Fetch(ctx context.Context) (*Advisories, error) {
	response, err := httpclient.EnsureSuccessful().Get(ctx, URL)
	if err != nil {
		return nil, fmt.Errorf("the plugin directory's advisories couldn't be fetched from %s: %w", URL, err)
	}
	advisories, err := Read(response.Text())
	if err != nil {
		return nil, fmt.Errorf("the plugin directory's advisories at %s can't be read: %w", URL, err)
	}

	return advisories, nil
}

// Read reads the advisories of file, an advisories.toml.
func Read(file string) (*Advisories, error) {
	var advisories Advisories
	if _, err := toml.Decode(file, &advisories); err != nil {
		return nil, err
	}
	for _, advisory := range advisories.Entries {
		for _, affected := range advisory.Affected {
			if affected.Introduced != "" && !semver.IsValid("v"+affected.Introduced) {
				return nil, fmt.Errorf("%s's introduced %q isn't a version such as 1.2.0", advisory.ID, affected.Introduced)
			}
			if affected.Fixed != "" && !semver.IsValid("v"+affected.Fixed) {
				return nil, fmt.Errorf("%s's fixed %q isn't a version such as 1.2.0", advisory.ID, affected.Fixed)
			}
		}
	}

	return &advisories, nil
}

// Of returns the advisories that name version of the plugin whose ID is
// plugin, as its module's version, such as v1.2.0. It has none for a version
// that isn't a module's, such as (devel).
func (a *Advisories) Of(plugin string, version *string) []doctor.Advisory {
	found := []doctor.Advisory{}
	if version == nil || !semver.IsValid(*version) {
		return found
	}
	for _, advisory := range a.Entries {
		if advisory.Plugin != plugin || len(advisory.Languages) > 0 && !slices.Contains(advisory.Languages, language) {
			continue
		}
		at := slices.IndexFunc(advisory.Affected, func(affected span) bool { return affected.holds(*version) })
		if at < 0 {
			continue
		}
		match := doctor.Advisory{ID: advisory.ID, Severity: advisory.Severity, Summary: advisory.Summary, URL: advisory.URL}
		if fixed := advisory.Affected[at].Fixed; fixed != "" {
			match.Fixed = new("v" + fixed)
		}
		found = append(found, match)
	}

	return found
}
