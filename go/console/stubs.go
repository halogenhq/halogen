package console

import (
	"context"
	"flag"
	"io/fs"
	"maps"
	"os"
	"path/filepath"
	"slices"
	"strings"

	"go.laravel.com/config"
	"go.laravel.com/console"
)

// stubsCommand is halogen:stubs, which copies the templates of the make:halogen-*
// generators, Halogen's and those of each panel's renderer, to
// stubs/halogen, where the generators read them from instead of their own,
// so that the application changes what they write.
type stubsCommand struct {
	force bool
}

// Name returns the command's name.
func (*stubsCommand) Name() string { return "halogen:stubs" }

// Description returns the command's summary.
func (*stubsCommand) Description() string {
	return "Copy the generators' templates to stubs/halogen"
}

// Flags declares --force, and -F for short, which replaces the templates
// that stubs/halogen has already.
func (s *stubsCommand) Flags(flags *flag.FlagSet) {
	flags.BoolVar(&s.force, "force", false, "Replace the templates that stubs/halogen has already")
	flags.BoolVar(&s.force, "F", false, "Replace the templates that stubs/halogen has already")
}

// Run copies each template that the application hasn't got, or with
// --force, every template.
func (s *stubsCommand) Run(ctx context.Context, c *console.Console) error {
	base := config.From(ctx).App.BasePath
	files := map[string][]byte{}
	if err := fs.WalkDir(stubs, "stubs", func(path string, entry fs.DirEntry, err error) error {
		if err != nil || entry.IsDir() {
			return err
		}
		files[strings.TrimPrefix(path, "stubs/")], err = stubs.ReadFile(path)

		return err
	}); err != nil {
		return err
	}
	for _, panel := range panelsOf(ctx) {
		renderer := panel.Info().Renderer
		for name, stub := range renderer.Bundle().Stubs {
			files[rendererStubFile(renderer, name)] = []byte(stub)
		}
	}
	written := 0
	for _, name := range slices.Sorted(maps.Keys(files)) {
		target := filepath.Join(base, stubsDir, name)
		if _, err := os.Stat(target); err == nil && !s.force {
			continue
		}
		if err := os.MkdirAll(filepath.Dir(target), 0o755); err != nil {
			return err
		}
		if err := os.WriteFile(target, files[name], 0o644); err != nil {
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
