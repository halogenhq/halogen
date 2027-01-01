package console

import (
	"context"
	"encoding/json/jsontext"
	"encoding/json/v2"
	"flag"
	"fmt"
	"strconv"
	"strings"

	"go.laravel.com/console"

	"halogenhq.dev/halogen/internal/advisories"
	"halogenhq.dev/halogen/internal/doctor"
)

// doctorCommand is halogen:doctor, which checks each of the application's panels:
// each resource against its model's table and its
// policy, and the panel against the defaults that are unsafe outside local
// development and the tables that its stores and imports need, and lists
// its plugins, themes and icon sets, the colors that are hard to read, and the words that each of its languages
// lacks a translation of. With --advisories it fetches the plugin
// directory's advisories, and warns about each plugin whose version one
// names. It reports, and fails only with --strict, or when the advisories
// can't be fetched.
type doctorCommand struct {
	advisories bool
	strict     bool
	json       bool
}

// Name returns the command's name.
func (*doctorCommand) Name() string { return "halogen:doctor" }

// Description returns the command's summary.
func (*doctorCommand) Description() string {
	return "Check the panels' resources against the database and the panels' settings"
}

// Flags declares --advisories, which checks the plugins' versions against
// the directory's advisories, --strict, which fails on a problem, and
// --json, which prints the report as JSON.
func (d *doctorCommand) Flags(flags *flag.FlagSet) {
	flags.BoolVar(&d.advisories, "advisories", false, "Fetch the plugin directory's advisories, and warn about each plugin whose version one names")
	flags.BoolVar(&d.strict, "strict", false, "Exit with a failure when there is a problem")
	flags.BoolVar(&d.json, "json", false, "Print the report as JSON on the standard output, rather than for a person")
}

// Run checks each panel and prints its report.
func (d *doctorCommand) Run(ctx context.Context, c *console.Console) error {
	panels := panelsOf(ctx)
	if len(panels) == 0 {
		return console.Usagef("no panel to check: list the application's panels among its packages in bootstrap/app.go")
	}
	var directory *advisories.Advisories
	if d.advisories {
		fetched, err := advisories.Fetch(ctx)
		if err != nil {
			return err
		}
		directory = fetched
	}
	var reports doctor.Reports
	for _, panel := range panels {
		report, err := panel.Checkup(ctx)
		if err != nil {
			return fmt.Errorf("the %s panel: %w", panel.ID(), err)
		}
		if directory != nil {
			for i, plugin := range report.Plugins {
				report.Plugins[i].Advisories = directory.Of(plugin.ID, plugin.Version)
			}
		}
		reports.Add(panel.ID(), report)
	}
	if d.json {
		output, err := json.Marshal(reports, jsontext.WithIndent("  "))
		if err != nil {
			return err
		}
		c.Line(string(output))
	} else {
		printReports(c, reports.Panels)
		switch reports.Problems {
		case 0:
			c.Success("No problems found.")
		case 1:
			c.Warn("1 problem found.")
		default:
			c.Warnf("%d problems found.", reports.Problems)
		}
	}
	if d.strict && reports.Problems > 0 {
		return console.Exit(1)
	}

	return nil
}

func printReports(c *console.Console, reports []doctor.PanelReport) {
	for _, report := range reports {
		if len(reports) == 1 {
			c.Info("Panel")
		} else {
			c.Infof("Panel `%s`", report.ID)
		}
		findings(c, report.Findings)
		if len(report.Plugins) > 0 {
			c.NewLine()
			c.Info("Plugins")
			var rows [][]string
			for _, plugin := range report.Plugins {
				rows = append(rows, pluginRow(plugin))
			}
			c.Table([]string{"Plugin", "Version", "Schema", "Asset modules", "Settings"}, rows)
			pluginAdvisories(c, report.Plugins)
		}
		if len(report.Themes) > 0 {
			c.NewLine()
			c.Info("Themes")
			var rows [][]string
			for _, theme := range report.Themes {
				rows = append(rows, []string{theme.ID, strconv.Itoa(theme.Contract)})
			}
			c.Table([]string{"Theme", "Theme contract"}, rows)
		}
		if len(report.IconSets) > 0 {
			c.NewLine()
			c.Info("Icon sets")
			var rows [][]string
			for _, set := range report.IconSets {
				rows = append(rows, []string{set.ID})
			}
			c.Table([]string{"Icon set"}, rows)
		}
		if len(report.Contrast) > 0 {
			c.NewLine()
			c.Info("Colors that are hard to read")
			for _, pair := range report.Contrast {
				c.Line(pair)
			}
		}
		for _, resource := range report.Resources {
			c.NewLine()
			c.Infof("Resource `%s`", resource.Slug)
			var rows [][]string
			for _, policy := range resource.Policy {
				rows = append(rows, []string{policy.Ability, policy.Method})
			}
			c.Table([]string{"Ability", "Policy method"}, rows)
			findings(c, resource.Findings)
			if len(resource.Growth) > 0 {
				c.Infof("As `%s` grows", resource.Slug)
				for _, advice := range resource.Growth {
					c.Line(advice)
				}
			}
		}
		for _, untranslated := range report.Untranslated {
			c.NewLine()
			c.Infof("Words without a translation in `lang/%s.json`", strings.ReplaceAll(untranslated.Locale, "-", "_"))
			for _, words := range untranslated.Words {
				c.Line(words)
			}
		}
		c.NewLine()
	}
}

func pluginRow(plugin doctor.Plugin) []string {
	version, modules := "-", "-"
	if plugin.Version != nil {
		version = *plugin.Version
	}
	var listed []string
	for _, module := range plugin.AssetModules {
		renderer := "custom elements"
		if module.Renderer != nil {
			renderer = *module.Renderer
		}
		listed = append(listed, module.Module+" ("+renderer+")")
	}
	if len(listed) > 0 {
		modules = strings.Join(listed, ", ")
	}

	return []string{plugin.ID + " (" + plugin.Name + ")", version, strconv.Itoa(plugin.Schema), modules, plugin.Settings}
}

func pluginAdvisories(c *console.Console, plugins []doctor.Plugin) {
	checked, named := false, false
	for _, plugin := range plugins {
		checked = checked || plugin.Advisories != nil
		for _, advisory := range plugin.Advisories {
			named = true
			c.Warnf("%s", advisoryLine(plugin, advisory))
		}
	}
	if checked && !named {
		c.Line("No advisories name the plugins' versions.")
	}
}

func advisoryLine(plugin doctor.Plugin, advisory doctor.Advisory) string {
	fix := "No version fixes it yet"
	if advisory.Fixed != nil {
		fix = "Update it to " + *advisory.Fixed
	}

	return fmt.Sprintf("The `%s` plugin %s has a %s severity advisory, %s: %s. %s: %s", plugin.ID, *plugin.Version, advisory.Severity, advisory.ID, strings.TrimSuffix(advisory.Summary, "."), fix, advisory.URL)
}

func findings(c *console.Console, found []doctor.Finding) {
	if len(found) == 0 {
		c.Line("No problems found.")
	}
	for _, finding := range found {
		c.Warn(finding.Text)
	}
}
