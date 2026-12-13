package halogen

import (
	"errors"
	"fmt"
	"slices"
	"strings"
)

// The panel's boot report: every problem of its configuration, joined, which
// Register fails with before it installs anything, so that the application
// fails when it starts rather than on a request. The resources' and the
// render hooks' problems are found as the panel checks them; what a setter
// finds as it runs, such as a plugin added twice, is noted at once.

// reservedSlugs are the first segments of the panel's own paths, beside its
// login page's, which a resource's or a page's slug would answer in their
// place: the panel's routes that exist, and those that the Rust edition's
// panel has, which the Go edition takes as it ports them.
var reservedSlugs = []string{
	"register", "logout", "auth", "email-change", "impersonation", "uploads", "verify-email", "password",
	"confirm-password", "database-notifications", "multi-factor-authentication", "queued-runs",
	"global-search", activitySlug, "mcp", "oauth", "access-tokens", "ai-clients", "locale", "broadcasting",
	"user-menu", "tenant-menu", "csp-reports", "ready",
}

// bootChecks is what the panel's setters found wrong as they ran, and the
// plugins they installed, with what each added.
type bootChecks struct {
	problems []error
	plugins  []installedPlugin
	// plugin is the plugin whose Register is adding to the panel, if any.
	plugin *installedPlugin
	// settings are the settings of one value that the setters set, each by
	// who set it first.
	settings []settingOwner
}

// installedPlugin is a plugin that the panel installed, by its ID, with the
// ranges of the panel's resources, render hooks and custom pages that it
// added.
type installedPlugin struct {
	value     any
	id        string
	name      string
	schema    int
	resources [2]int
	hooks     [2]int
	pages     [2]int
}

// problem notes a problem of the panel's configuration, which names the
// plugin that is registering, if any.
func (c *bootChecks) problem(err error) {
	if c.plugin != nil {
		err = fmt.Errorf("the %s plugin: %w", c.plugin.id, err)
	}
	c.problems = append(c.problems, err)
}

// pluginOf returns the ID of the plugin that added the index-th item of
// kind, or "" for the host's. A plugin that another installs comes after it,
// so the last one whose range holds the item added it.
func (c *bootChecks) pluginOf(kind func(plugin installedPlugin) [2]int, index int) string {
	for _, plugin := range slices.Backward(c.plugins) {
		if added := kind(plugin); index >= added[0] && index < added[1] {
			return plugin.id
		}
	}

	return ""
}

// Check returns every problem that keeps the panel from booting, joined, or
// nil when it boots: what Register fails with, before it installs anything.
// halogentest.AssertPanelBoots runs it in a test.
func (p *Panel[U]) Check() error {
	problems := append(p.problems(), p.notifications.problems(p.id)...)
	problems = append(problems, p.pageProblems()...)
	problems = append(problems, p.accountProblems()...)
	problems = append(problems, p.factorProblems()...)
	problems = append(problems, p.AccountProblems(p.tenancy != nil, p.loginField)...)
	problems = append(problems, p.extensionProblems()...)
	problems = append(problems, p.globalSearchProblems()...)
	for _, problem := range p.languages.boot() {
		problems = append(problems, fmt.Errorf("halogen: the %s panel: %w", p.id, problem))
	}
	if p.renderer != nil {
		for _, problem := range rendererProblems(p.renderer) {
			problems = append(problems, fmt.Errorf("halogen: the %s panel: %w", p.id, problem))
		}
	}
	booted := map[AnyResource]bool{}
	for _, resource := range p.resources {
		booted[resource] = resource.Boot() == nil
	}
	problems = append(problems, p.moduleProblems(booted)...)
	problems = append(problems, p.schemaProblems(booted)...)
	problems = append(problems, p.partProblems(booted)...)

	return errors.Join(problems...)
}

// owner returns what, such as "posts resource", as the panel's, or as the
// plugin's that added it.
func (p *Panel[U]) owner(what, plugin string) string {
	if plugin != "" {
		return fmt.Sprintf("the %s panel's %s plugin's %s", p.id, plugin, what)
	}

	return fmt.Sprintf("the %s panel's %s", p.id, what)
}

// setterProblems returns what the panel's setters found as they ran, and
// what its Content Security Policy refused.
func (p *Panel[U]) setterProblems() []error {
	problems := make([]error, 0, len(p.checks.problems)+len(p.csp.problems))
	for _, problem := range p.checks.problems {
		problems = append(problems, fmt.Errorf("halogen: the %s panel: %w", p.id, problem))
	}
	for _, problem := range p.csp.problems {
		problems = append(problems, fmt.Errorf("halogen: the %s panel's Content Security Policy: %w", p.id, problem))
	}

	return problems
}

// slugProblems returns the slugs of the panel's resources and pages that
// one of its own paths takes, and those that a resource and a page, or two
// pages, share. resources holds the resources' slugs, by their owners; two
// resources of one slug are the resources' own problem.
func (p *Panel[U]) slugProblems(resources [][2]string) []error {
	var problems []error
	taken := slices.Clone(resources)
	for i, page := range p.customPages {
		slug := page.slug
		owner := p.owner(slug+" page", p.checks.pluginOf(func(plugin installedPlugin) [2]int { return plugin.pages }, i))
		if other := slices.IndexFunc(taken, func(entry [2]string) bool { return entry[0] == slug }); other >= 0 {
			problems = append(problems, fmt.Errorf("halogen: %s has the slug %s of %s, so only one would be reachable: give each its own", owner, slug, taken[other][1]))
			continue
		}
		taken = append(taken, [2]string{slug, owner})
	}
	for _, entry := range taken {
		if first := firstSegment(entry[0]); slices.Contains(p.accountSlugs(), first) || slices.Contains(reservedSlugs, first) {
			problems = append(problems, fmt.Errorf("halogen: %s has the slug %s, one of the panel's own paths, whose routes would answer in its place: give it another", entry[1], entry[0]))
		}
	}

	return problems
}

// firstSegment returns the first path segment of slug.
func firstSegment(slug string) string {
	first, _, _ := strings.Cut(slug, "/")

	return first
}
