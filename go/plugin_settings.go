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

// A security setting that a plugin turned off would weaken every host that installs it, set or not.
func (c *bootChecks) hostOnly(setting string) {
	if c.plugin != nil {
		c.problem(fmt.Errorf("it sets %s, which only the host may set, since it weakens the panel's security: drop it from the plugin, and let its docs ask the host to call %s where the host wants it", setting, setting))
	}
}

func (c *bootChecks) isSet(setting string) bool {
	return slices.ContainsFunc(c.settings, func(owner settingOwner) bool { return owner.setting == setting })
}
