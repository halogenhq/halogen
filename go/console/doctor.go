package console

import (
	"context"
	"encoding/json/jsontext"
	"encoding/json/v2"
	"flag"
	"fmt"
	"strconv"
	"strings"

	"go.laravel.com/auth"
	"go.laravel.com/console"

	"halogenhq.dev/halogen"
	"halogenhq.dev/halogen/doctor"
)

// Doctor is halogen:doctor, which checks each panel that the application
// lists in Commands: each resource against its model's table and its
// policy, and the panel against the defaults that are unsafe outside local
// development and the tables that its stores and imports need, and lists
// its plugins. It reports, and fails only with --strict.
type Doctor[U auth.Authenticatable] struct {
	panels []*halogen.Panel[U]
	strict bool
	json   bool
}

// Name returns the command's name.
func (*Doctor[U]) Name() string { return "halogen:doctor" }

// Description returns the command's summary.
func (*Doctor[U]) Description() string {
	return "Check the panels' resources against the database and the panels' settings"
}

// Flags declares --strict, which fails on a problem, and --json, which
// prints the report as JSON.
func (d *Doctor[U]) Flags(flags *flag.FlagSet) {
	flags.BoolVar(&d.strict, "strict", false, "Exit with a failure when there is a problem")
	flags.BoolVar(&d.json, "json", false, "Print the report as JSON on the standard output, rather than for a person")
}

// panelReport is a panel's report, under the panel's ID.
type panelReport struct {
	ID string `json:"id"`
	doctor.Report
}

// Run checks each panel and prints its report.
func (d *Doctor[U]) Run(ctx context.Context, c *console.Console) error {
	if len(d.panels) == 0 {
		return console.Usagef("no panel to check: list the application's panels in console.Commands, as console.Commands[models.User](admin.Panel())")
	}
	var reports []panelReport
	count := 0
	for _, panel := range d.panels {
		report, err := panel.Checkup(ctx)
		if err != nil {
			return fmt.Errorf("the %s panel: %w", panel.ID(), err)
		}
		reports = append(reports, panelReport{ID: panel.ID(), Report: report})
		count += report.Count()
	}
	if d.json {
		output, err := json.Marshal(struct {
			Panels   []panelReport `json:"panels"`
			Problems int           `json:"problems"`
		}{reports, count}, jsontext.WithIndent("  "))
		if err != nil {
			return err
		}
		c.Line(string(output))
	} else {
		printReports(c, reports)
		if count == 0 {
			c.Success("No problems found.")
		} else {
			c.Warnf("%d problems found.", count)
		}
	}
	if d.strict && count > 0 {
		return console.Exit(1)
	}

	return nil
}

// printReports prints each panel's report for a person: its problems, its
// plugins, and each resource's abilities and problems.
func printReports(c *console.Console, reports []panelReport) {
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
		}
		for _, resource := range report.Resources {
			c.NewLine()
			c.Infof("Resource `%s`", resource.Slug)
			var rows [][]string
			for _, policy := range resource.Policy {
				rows = append(rows, []string{policy.Ability, policy.Function})
			}
			c.Table([]string{"Ability", "Policy function"}, rows)
			findings(c, resource.Findings)
		}
		c.NewLine()
	}
}

// pluginRow returns a plugin's row of the doctor's table: its ID and type,
// its version, its schema version, each asset module with its renderer, and
// its settings.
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

// findings prints each of a report's problems, or that it has none.
func findings(c *console.Console, found []string) {
	if len(found) == 0 {
		c.Line("No problems found.")
	}
	for _, finding := range found {
		c.Warn(finding)
	}
}
