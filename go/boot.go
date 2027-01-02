package halogen

import (
	"errors"
	"fmt"
	"slices"
	"strings"

	"halogenhq.dev/halogen/internal/callsite"
	"halogenhq.dev/halogen/internal/names"
)

// The panel's boot report: every problem of its configuration, joined, which
// Register fails with before it installs anything, so that the application
// fails when it starts rather than on a request. The resources' and the
// render hooks' problems are found as the panel checks them; what a setter
// finds as it runs, such as a plugin added twice, is noted at once.

type bootChecks struct {
	problems []error
	plugins  []installedPlugin
	// Set while its Register adds to the panel.
	plugin   *installedPlugin
	settings []settingOwner
}

type installedPlugin struct {
	value     any
	id        string
	name      string
	schema    int
	resources [2]int
	hooks     [2]int
	pages     [2]int
}

func (c *bootChecks) problem(err error) {
	err = callsite.Here().At(err)
	if c.plugin != nil {
		err = callsite.Within("the "+c.plugin.id+" plugin", err)
	}
	c.problems = append(c.problems, err)
}

// A plugin that another installs comes after it, so the last one whose range holds the item added it.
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
	return p.engine.check()
}

func (p *panel) check() error {
	languages := p.languages.boot()
	problems := append(p.problems(), p.notifications.problems(p.id)...)
	problems = append(problems, p.pageProblems()...)
	problems = append(problems, p.accountProblems()...)
	problems = append(problems, p.factorProblems()...)
	problems = append(problems, p.passkeyLoginProblems()...)
	problems = append(problems, p.accountDeletionProblems()...)
	problems = append(problems, p.accounts.Problems(p.tenancy != nil, p.loginField)...)
	problems = append(problems, p.extensionProblems()...)
	problems = append(problems, p.forgetterProblems()...)
	problems = append(problems, p.globalSearchProblems()...)
	for _, problem := range languages {
		problems = append(problems, callsite.Within("halogen: the "+p.id+" panel", problem))
	}
	if p.renderer != nil {
		problems = append(problems, p.rendererProblems())
	}
	booted := map[*resource]bool{}
	for _, resource := range p.resources {
		booted[resource] = resource.boot() == nil
	}
	problems = append(problems, p.moduleProblems(booted)...)
	problems = append(problems, p.schemaProblems(booted)...)
	problems = append(problems, p.enumProblems(booted)...)
	problems = append(problems, p.partProblems(booted)...)
	problems = append(problems, p.queuedPageProblems()...)
	problems = append(problems, p.translationProblems(booted)...)
	problems = append(problems, p.aiProblems()...)
	problems = append(problems, p.abilityProblems()...)

	return p.site.At(errors.Join(problems...))
}

func (p *panel) owner(what, plugin string) string {
	if plugin != "" {
		return fmt.Sprintf("the %s panel's %s plugin's %s", p.id, plugin, what)
	}

	return fmt.Sprintf("the %s panel's %s", p.id, what)
}

func (p *panel) setterProblems() []error {
	problems := make([]error, 0, len(p.checks.problems)+len(p.csp.problems))
	for _, problem := range p.checks.problems {
		problems = append(problems, callsite.Within("halogen: the "+p.id+" panel", problem))
	}
	for _, problem := range p.csp.problems {
		problems = append(problems, callsite.Within("halogen: the "+p.id+" panel's Content Security Policy", problem))
	}

	return problems
}

// Two resources of one slug are the resources' own problem.
func (p *panel) slugProblems(resources [][2]string) []error {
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
	own := p.ownSlugs()
	for _, entry := range taken {
		if first := firstSegment(entry[0]); slices.Contains(own, first) || names.IsReserved(first) {
			problems = append(problems, fmt.Errorf("halogen: %s has the slug %s, one of the panel's own paths, whose routes would answer in its place: give it another", entry[1], entry[0]))
		}
	}

	return problems
}

// The paths that the panel takes as its settings turn them on, beside those that every panel takes: the account pages',
// the Activity page's, and the home dashboard's actions and options.
func (p *panel) ownSlugs() []string {
	own := []string{"login", "forgot-password", "reset-password", "register"}
	if p.activity.page != nil {
		own = append(own, activitySlug)
	}
	if slices.ContainsFunc(p.dashboards, (*dashboard).isHome) {
		own = append(own, "actions", "fields")
	}

	return own
}

func firstSegment(slug string) string {
	first, _, _ := strings.Cut(slug, "/")

	return first
}
