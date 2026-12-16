package console

import (
	"bytes"
	"context"
	"fmt"

	"go.laravel.com/auth"
	"go.laravel.com/config"
	"go.laravel.com/console"

	"halogenhq.dev/halogen"
	"halogenhq.dev/halogen/internal/ssr"
)

// SSR is halogen:ssr, which writes what renders the pages of the panels
// with Panel.SSR on the server to bootstrap/ssr: the renderer's halogen.js,
// the panels' messages and versions in halogen.json, and app.js, which
// serves them, unless the application has one of its own. Run it on each
// deploy, after the application's frontend builds and before
// node bootstrap/ssr/app.js starts.
type SSR[U auth.Authenticatable] struct {
	panels []*halogen.Panel[U]
}

// Name returns the command's name.
func (*SSR[U]) Name() string { return "halogen:ssr" }

// Description returns the command's summary.
func (*SSR[U]) Description() string {
	return "Write the panels' server-side rendering to bootstrap/ssr"
}

// Run writes the files of the panels that render on the server.
func (s *SSR[U]) Run(ctx context.Context, c *console.Console) error {
	var renderer []byte
	var panels ssr.Panels
	var first string
	for _, panel := range s.panels {
		rendering, ok, err := panel.ServerRendering()
		if err != nil {
			return fmt.Errorf("the %s panel: %w", panel.ID(), err)
		}
		if !ok {
			continue
		}
		if renderer != nil && !bytes.Equal(renderer, rendering.Bundle) {
			return fmt.Errorf("the %s and %s panels have different renderers, and the application's one SSR server runs one: drop SSR from either", first, panel.ID())
		}
		if renderer == nil {
			renderer, first = rendering.Bundle, panel.ID()
		}
		panels.Add(rendering.Messages, rendering.Version)
	}
	if renderer == nil {
		return console.Usagef("no panel renders on the server: add SSR() to one, and list the application's panels in console.Commands, as console.Commands[models.User](admin.Panel())")
	}
	isOwnServer, err := ssr.Write(config.From(ctx).App.BasePath, renderer, panels)
	if err != nil {
		return err
	}
	if isOwnServer {
		c.Info("`bootstrap/ssr/app.js` is the application's own: hand it Halogen's pages with `halogen.js`.")
	}
	c.Success("Wrote the panels' server-side rendering to `bootstrap/ssr`.")
	c.Line("Set `INERTIA_SSR=true`, and run `node bootstrap/ssr/app.js` beside the application.")

	return nil
}
