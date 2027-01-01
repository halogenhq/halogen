package console

import (
	"context"
	"flag"
	"path/filepath"
	"strconv"

	"go.laravel.com/config"
	"go.laravel.com/console"
)

const (
	themeEntry  = "resources/css/halogen/theme.css"
	themeOutput = "public/build/halogen/theme.css"
	themeURL    = "/build/halogen/theme.css"
)

// makeThemeCommand is make:halogen-theme, which writes the Tailwind entry that compiles the renderer's stylesheet with
// the utilities of the application's components.
type makeThemeCommand struct {
	dir string
}

// Name returns the command's name.
func (*makeThemeCommand) Name() string { return "make:halogen-theme" }

// Description returns the command's summary.
func (*makeThemeCommand) Description() string { return "Create the panel's theme" }

// Flags declares --dir.
func (m *makeThemeCommand) Flags(flags *flag.FlagSet) {
	flags.StringVar(&m.dir, "dir", panelDir, "The ID of the panel whose renderer's stylesheet the theme compiles")
}

// Run writes the theme.
func (m *makeThemeCommand) Run(ctx context.Context, c *console.Console) error {
	renderer, err := panelRenderer(ctx, m.dir)
	if err != nil {
		return err
	}
	base := config.From(ctx).App.BasePath
	if err := missing(base, themeEntry); err != nil {
		return err
	}
	stub, err := rendererStub(base, renderer, "theme.css")
	if err != nil {
		return err
	}
	theme := renderStub(stub, map[string]string{"stylesheet": renderer.Bundle().Stylesheet, "build": "npm run build:halogen-theme"})
	if err := create(filepath.Join(base, themeEntry), []byte(theme)); err != nil {
		return err
	}
	c.Successf("Theme created at `%s`.", themeEntry)
	build := "tailwindcss -i " + themeEntry + " -o " + themeOutput
	scripts := packageScripts{
		scripts:  [][2]string{{"build:halogen-theme", build + " --minify"}, {"watch:halogen-theme", build + " --watch"}},
		build:    "build:halogen-theme",
		packages: []string{"tailwindcss", "@tailwindcss/cli", renderer.Bundle().Package},
	}
	if err := scripts.write(c, base); err != nil {
		return err
	}

	return line{method: "Theme", item: strconv.Quote(themeURL), isSingle: true}.addToPanel(c, base, m.dir)
}
