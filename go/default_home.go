package halogen

import (
	"path"
	"slices"
	"strings"

	"go.laravel.com/config"
	"go.laravel.com/web"

	"halogenhq.dev/halogen/internal/pages"
	"halogenhq.dev/halogen/schema"
)

// What the home of a panel without a dashboard says beside the menu that every page has.
func (p *panel) defaultHome(r *web.Request) (pages.Dashboard, error) {
	if p.isEmpty() {
		return pages.Dashboard{Guide: p.homeGuide(r)}, nil
	}
	if !config.From(r).App.Debug {
		return pages.Dashboard{}, nil
	}
	hidden, err := p.hiddenResources(r)

	return pages.Dashboard{HiddenResources: hidden}, err
}

// The profile and a tenant's pages belong to an account, so a panel that has them alone is empty.
func (p *panel) isEmpty() bool {
	return len(p.resources)+len(p.dashboards)+len(p.customPages) == 0 && !slices.ContainsFunc(p.pages, p.inSidebar)
}

func (p *panel) homeGuide(r *web.Request) *schema.HomeGuide {
	file, _, _ := strings.Cut(p.site.String(), ":")
	guide := &schema.HomeGuide{
		AccessFile:       file,
		DashboardCommand: "laravel make:halogen-dashboard Overview --home",
		DocsURL:          "https://halogenhq.dev/go/docs/0.x/getting-started/quickstart",
		ResourceCommand:  "laravel make:halogen-resource Product --generate",
	}
	if dir := path.Dir(file); dir != "admin" {
		guide.ResourceCommand += " --dir " + dir
		guide.DashboardCommand += " --dir " + dir
	}
	if config.From(r).App.Env == config.Local {
		guide.IsLocal = new(true)
	}

	return guide
}

// Those that the menu would list for a user whom their policies let in.
func (p *panel) hiddenResources(r *web.Request) ([]schema.HiddenResource, error) {
	var hidden []schema.HiddenResource
	for _, resource := range p.resources {
		if resource.isNested() || !resource.hasPages() || resource.navigationPlace().Without {
			continue
		}
		allowed, err := isAllowed(resource.authorizeViewAny(r))
		if err != nil {
			return nil, err
		}
		if allowed {
			continue
		}
		hidden = append(hidden, schema.HiddenResource{
			Label:        resource.navigationItem(r, "").Label,
			PolicyMethod: resource.abilityName("view_any"),
		})
	}

	return hidden, nil
}
