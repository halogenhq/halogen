package halogen

import (
	"fmt"
	"slices"
)

// settingOwner is who set a panel's setting of one value first: the host,
// or the plugin whose ID it holds.
type settingOwner struct {
	setting, plugin string
	byPlugin        bool
}

// sets notes that a setter sets setting, a setting of one value such as
// Density, which a plugin may set only when neither the host nor another
// plugin did before it, since the plugin's value would replace theirs. The
// host settles a setting that it sets after a plugin.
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

// isSet reports whether a setter set setting.
func (c *bootChecks) isSet(setting string) bool {
	return slices.ContainsFunc(c.settings, func(owner settingOwner) bool { return owner.setting == setting })
}
