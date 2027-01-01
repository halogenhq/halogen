package webhooks

import (
	"context"
	"errors"

	laravel "go.laravel.com"
)

// The plugin as each panel added it, which a job reads, since a job may run
// for a panel without it.
type installed struct {
	panels    []installedPanel
	listensTo map[string]bool
}

type installedPanel struct {
	hasTenancy bool
	settings   *settings
}

func installedIn(ctx context.Context) *installed { return laravel.ServicesOf[*installed](ctx) }

func (i *installed) add(hasTenancy bool, settings *settings) {
	if i.listensTo == nil {
		i.listensTo = map[string]bool{}
	}
	i.panels = append(i.panels, installedPanel{hasTenancy, settings})
}

func (i *installed) hasOneWithoutTenants() bool {
	for _, panel := range i.panels {
		if !panel.hasTenancy {
			return true
		}
	}

	return false
}

// The settings that a webhook of tenant is sent with: those of the first
// panel that keeps webhooks of the same kind, a tenant's or the
// application's.
func (i *installed) of(tenant string) (*settings, error) {
	if len(i.panels) == 0 {
		return nil, errors.New("webhooks: no panel has the plugin")
	}
	for _, panel := range i.panels {
		if panel.hasTenancy == (tenant != "") {
			return panel.settings, nil
		}
	}

	return i.panels[0].settings, nil
}
