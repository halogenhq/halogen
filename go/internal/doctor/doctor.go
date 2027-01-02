// Package doctor holds the report of a panel's checkup, as halogen:doctor
// prints it, the development server's doctor tool answers it and the
// readiness route reads it: the panel's defaults that are unsafe outside
// local development, its plugins, themes and icon sets, and each resource's
// problems with the name of the policy method that decides each of its
// abilities.
package doctor

import "slices"

// Finding is one thing that halogen:doctor found. The report's JSON holds
// its text alone.
type Finding struct {
	Text string
	// IsBlocker is whether the panel can't serve while it lasts, which the
	// readiness route answers 503 for.
	IsBlocker bool
	// IsChoice is whether the application's code states it on purpose, which
	// counts as no problem.
	IsChoice bool
}

// Blocker returns a finding that keeps the panel from serving, such as a
// missing table.
func Blocker(text string) Finding {
	return Finding{Text: text, IsBlocker: true}
}

// Advice returns a finding that the panel serves with, such as a missing
// index.
func Advice(text string) Finding {
	return Finding{Text: text}
}

// Choice returns a finding that the application's code states on purpose, such
// as WithoutProjection.
func Choice(text string) Finding {
	return Finding{Text: text, IsChoice: true}
}

// MarshalText implements encoding.TextMarshaler.
func (f Finding) MarshalText() ([]byte, error) {
	return []byte(f.Text), nil
}

// Report is what halogen:doctor found of a panel: its own problems, its
// plugins, themes and icon sets, each resource's problems, and the words that
// its languages read in English.
type Report struct {
	Findings []Finding `json:"findings"`
	Plugins  []Plugin  `json:"plugins"`
	Themes   []Theme   `json:"themes"`
	IconSets []IconSet `json:"iconSets"`
	// Contrast is the pairs of tokens that the panel's stylesheets and colors
	// leave hard to read. It may mean to, so each counts as no problem.
	Contrast  []string   `json:"contrast,omitempty"`
	Resources []Resource `json:"resources"`
	// Untranslated are advice, which counts as no problem.
	Untranslated []Locale `json:"untranslated,omitempty"`
}

// Locale is the words of the labels that a panel declares and one of its
// languages reads in English, which the application's lang file of the
// language lacks.
type Locale struct {
	Locale string   `json:"locale"`
	Words  []string `json:"words"`
}

// PanelReport is the report of the panel whose ID is ID.
type PanelReport struct {
	ID string `json:"id"`
	Report
}

// Reports are the reports of an application's panels, as halogen:doctor
// --json prints them.
type Reports struct {
	Panels []PanelReport `json:"panels"`
	// Advisories are Halogen's advisories that name its version, with
	// halogen:doctor --advisories, and nil without it or for a version that
	// isn't known.
	Advisories []Advisory `json:"advisories,omitzero"`
	// Problems is how many problems the panels' reports and the advisories
	// hold together.
	Problems int `json:"problems"`
}

// Add adds the report of the panel whose ID is id.
func (r *Reports) Add(id string, report Report) {
	r.Panels = append(r.Panels, PanelReport{ID: id, Report: report})
	r.Problems += report.Count()
}

// Advise adds the advisories that name Halogen's version.
func (r *Reports) Advise(advisories []Advisory) {
	r.Advisories = advisories
	r.Problems += len(advisories)
}

// Plugin is one of the panel's plugins, which a plugin's issue template asks
// for first.
type Plugin struct {
	// ID is the plugin's ID, such as redirects.
	ID string `json:"id"`
	// Name is its type, such as redirects.Plugin[models.User].
	Name string `json:"name"`
	// Version is the version of its module that the application was built
	// with, (devel) for the application's own module or one that a replace
	// directive points at a directory, or nil when the binary records none.
	Version *string `json:"version"`
	// Schema is the schema version that its bundle was built for.
	Schema int `json:"schema"`
	// AssetModules are its asset modules.
	AssetModules []AssetModule `json:"assetModules"`
	// Settings is checked for a plugin whose CheckSettings checks the
	// deployment's settings at boot, and none for one without settings.
	Settings string `json:"settings"`
	// Advisories are the plugin directory's advisories that name its
	// version, with halogen:doctor --advisories, and nil without it.
	Advisories []Advisory `json:"advisories,omitzero"`
}

// Advisory is one of the plugin directory's or of Halogen's advisories that
// names an installed version.
type Advisory struct {
	// ID is its ID in the directory, such as HALOGEN-2026-0001, or on GitHub,
	// such as GHSA-6q8m-h592-r27r.
	ID string `json:"id"`
	// Severity is low, medium, high or critical.
	Severity string `json:"severity"`
	// Summary says what it lets someone do, in one sentence.
	Summary string `json:"summary"`
	// URL is the page that describes it.
	URL string `json:"url"`
	// Fixed is the first version that fixes it, or nil when none does.
	Fixed *string `json:"fixed"`
}

// AssetModule is one of a plugin's asset modules, and the renderer whose
// panels load it.
type AssetModule struct {
	// Module is its URL, or its namespace and path, such as
	// redirects/redirects.js.
	Module string `json:"module"`
	// Renderer is the ID of the renderer that it is written for, or nil for
	// custom elements, which every renderer hosts.
	Renderer *string `json:"renderer"`
}

// Theme is one of the panel's theme presets.
type Theme struct {
	// ID is the theme's ID, such as soft-theme.
	ID string `json:"id"`
	// Contract is the version of the theme contract that it targets.
	Contract int `json:"contract"`
}

// IconSet is one of the panel's icon sets.
type IconSet struct {
	// ID is the set's ID, such as phosphor-icons.
	ID string `json:"id"`
}

// Count returns how many problems the report holds, the panel's, its
// plugins' advisories and its resources' together.
func (r Report) Count() int {
	count := problems(r.Findings)
	for _, plugin := range r.Plugins {
		count += len(plugin.Advisories)
	}
	for _, resource := range r.Resources {
		count += problems(resource.Findings)
	}

	return count
}

func problems(findings []Finding) int {
	count := 0
	for _, finding := range findings {
		if !finding.IsChoice {
			count++
		}
	}

	return count
}

// IsReady reports whether the panel can serve: no finding of its own or of
// its resources is a blocker.
func (r Report) IsReady() bool {
	return len(r.Blockers()) == 0
}

// Blockers returns the findings that keep the panel from serving, its own
// before its resources'.
func (r Report) Blockers() []string {
	findings := slices.Clone(r.Findings)
	for _, resource := range r.Resources {
		findings = append(findings, resource.Findings...)
	}
	var blockers []string
	for _, finding := range findings {
		if finding.IsBlocker {
			blockers = append(blockers, finding.Text)
		}
	}

	return blockers
}

// Resource is what halogen:doctor found of a resource.
type Resource struct {
	Slug     string    `json:"slug"`
	Policy   []Policy  `json:"policy"`
	Findings []Finding `json:"findings"`
	// Growth is what its many rows make slow. It is advice, which counts as
	// no problem.
	Growth []string `json:"growth,omitempty"`
}

// Policy is one of a resource's abilities and the name of the policy's
// ability that decides it, such as view and PostPolicy::update for a
// policy without View.
type Policy struct {
	Ability string `json:"ability"`
	Method  string `json:"method"`
}
