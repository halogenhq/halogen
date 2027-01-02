package halogen

import (
	"fmt"
	"slices"
)

type settingOwner struct {
	setting, plugin string
	byPlugin        bool
}

// A plugin's value would replace the host's or another plugin's, so it may set only what neither has set.
func (c *bootChecks) sets(setting string) {
	plugin, byPlugin := "", c.plugin != nil
	if byPlugin {
		plugin = c.plugin.id
	}
	for _, first := range c.settings {
		if first.setting != setting {
			continue
		}
		if !byPlugin || first.byPlugin && first.plugin == plugin {
			return
		}
		if first.byPlugin {
			c.problem(fmt.Errorf("it sets %s, which the %s plugin sets as well: keep one, by configuring one plugin without its own", setting, first.plugin))
		} else {
			c.problem(fmt.Errorf("it sets %s, which the panel sets as well: keep one, by dropping the panel's or by configuring the plugin without its own", setting))
		}
		return
	}
	c.settings = append(c.settings, settingOwner{setting: setting, plugin: plugin, byPlugin: byPlugin})
}

// setsBeside notes a setting of the host's that no plugin's conflicts with.
func (c *bootChecks) setsBeside(setting string) {
	if c.plugin == nil && !c.isSet(setting) {
		c.settings = append(c.settings, settingOwner{setting: setting})
	}
}

// What the panel sets of a feature that it leaves out. A plugin's setting may wait for the feature.
func (p *panel) settingProblems() []error {
	var problems []error
	for _, feature := range []struct {
		lacks    bool
		settings []string
		lack     string
	}{
		{p.notifications.store == nil, []string{"DatabaseNotificationsPosition", "DatabaseNotificationsPollingInterval", "WithoutDatabaseNotificationsPolling"}, "sets up the bell, and the panel has none: add DatabaseNotifications"},
		{p.collaboration.drafts == nil, []string{"CollaborationDraftRetention"}, "prunes drafts that the panel doesn't keep: add CollaborationDrafts"},
		{p.activity.log == nil, []string{"ActivityLogRetention", "ActivityLogPage"}, "needs the activity log, which the panel doesn't keep: add ActivityLog"},
		{p.activity.page == nil, []string{"ActivityLogExport"}, "exports what the Activity page shows, and the panel has none: add ActivityLogPage"},
		{p.palette.disabled, []string{"GlobalSearchDebounce", "GlobalSearchKeyBindings", "WithoutSplitGlobalSearchTerms"}, "sets up the global search, and the panel has none: drop it, or WithoutGlobalSearch"},
		{p.shell.brand.BrandLogo == nil, []string{"DarkModeBrandLogo", "BrandLogoHeight"}, "goes with a logo, and the panel has none: add BrandLogo"},
	} {
		for _, owner := range p.checks.settings {
			if feature.lacks && !owner.byPlugin && slices.Contains(feature.settings, owner.setting) {
				problems = append(problems, fmt.Errorf("halogen: the %s panel: %s %s", p.id, owner.setting, feature.lack))
			}
		}
	}

	return problems
}

// A security setting that a plugin turned off would weaken every host that installs it, set or not.
func (c *bootChecks) hostOnly(setting string) {
	if c.plugin != nil {
		c.problem(fmt.Errorf("it sets %s, which only the host may set, since it weakens the panel's security: drop it from the plugin, and let its docs ask the host to call %s where the host wants it", setting, setting))
	}
}

func (c *bootChecks) isSet(setting string) bool {
	return slices.ContainsFunc(c.settings, func(owner settingOwner) bool { return owner.setting == setting })
}
