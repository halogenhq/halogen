package console

import (
	"context"
	"flag"
	"fmt"
	"os"
	"strings"

	"go.laravel.com/console"
)

// openAPICommand is halogen:openapi, which writes the OpenAPI 3.1 document of a panel's HTTP API, as GET {panel}/api/openapi.json
// answers it, for a client generator or a CI check of what the API serves: to standard output, or to a file. The
// panel is the only one with an API unless --panel names one.
type openAPICommand struct {
	panel  string
	output string
}

// Name returns the command's name.
func (*openAPICommand) Name() string { return "halogen:openapi" }

// Description returns the command's summary.
func (*openAPICommand) Description() string {
	return "Write the OpenAPI document of a panel's HTTP API"
}

// Flags declares --panel, the ID of the panel whose API to describe, and --output, the file to write to.
func (o *openAPICommand) Flags(flags *flag.FlagSet) {
	flags.StringVar(&o.panel, "panel", "", "The ID of the panel whose API to describe, such as admin")
	flags.StringVar(&o.output, "output", "", "The file to write the document to, rather than standard output")
}

// Run writes the document of the chosen panel's API.
func (o *openAPICommand) Run(ctx context.Context, c *console.Console) error {
	var serving []string
	var document []byte
	for _, panel := range panelsOf(ctx) {
		if o.panel != "" && panel.ID() != o.panel {
			continue
		}
		described, ok, err := panel.OpenAPIDocument(ctx)
		if err != nil {
			return fmt.Errorf("the %s panel: %w", panel.ID(), err)
		}
		if ok {
			serving, document = append(serving, panel.ID()), described
		}
	}
	switch {
	case len(serving) == 0 && o.panel != "":
		return console.Usagef("no panel %s serves an API: add API(api.New()) to it", o.panel)
	case len(serving) == 0:
		return console.Usagef("no panel serves an API: add API(api.New()) to one")
	case len(serving) > 1:
		return console.Usagef("the panels %s serve an API: name one with --panel", strings.Join(serving, ", "))
	}
	if o.output == "" {
		c.Line(string(document))
		return nil
	}
	if err := os.WriteFile(o.output, append(document, '\n'), 0o644); err != nil {
		return err
	}
	c.Successf("Wrote the OpenAPI document to `%s`.", o.output)

	return nil
}
