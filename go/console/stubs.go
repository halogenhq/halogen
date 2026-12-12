package console

import (
	"context"
	"flag"
	"io/fs"
	"os"
	"path/filepath"

	"go.laravel.com/config"
	"go.laravel.com/console"
)

// Stubs is halogen:stubs, which copies the templates of the make:halogen-*
// generators to stubs/halogen, where the generators read them from instead
// of their own, so that the application changes what they write.
type Stubs struct {
	force bool
}

// Name returns the command's name.
func (*Stubs) Name() string { return "halogen:stubs" }

// Description returns the command's summary.
func (*Stubs) Description() string {
	return "Copy the generators' templates to stubs/halogen"
}

// Flags declares --force, and -F for short, which replaces the templates
// that stubs/halogen has already.
func (s *Stubs) Flags(flags *flag.FlagSet) {
	flags.BoolVar(&s.force, "force", false, "Replace the templates that stubs/halogen has already")
	flags.BoolVar(&s.force, "F", false, "Replace the templates that stubs/halogen has already")
}

// Run copies each template that the application hasn't got, or with
// --force, every template.
func (s *Stubs) Run(ctx context.Context, c *console.Console) error {
	base := config.From(ctx).App.BasePath
	names, err := fs.Glob(stubs, "stubs/*.stub")
	if err != nil {
		return err
	}
	written := 0
	for _, name := range names {
		target := filepath.Join(base, stubsDir, filepath.Base(name))
		if _, err := os.Stat(target); err == nil && !s.force {
			continue
		}
		data, err := stubs.ReadFile(name)
		if err != nil {
			return err
		}
		if err := os.MkdirAll(filepath.Dir(target), 0o755); err != nil {
			return err
		}
		if err := os.WriteFile(target, data, 0o644); err != nil {
			return err
		}
		written++
	}
	if written == 0 {
		c.Successf("%s has every template already. Pass --force to replace them with Halogen's.", stubsDir)
		return nil
	}
	c.Successf("Copied %d templates to %s. The `make:halogen-*` commands write from them.", written, stubsDir)

	return nil
}
