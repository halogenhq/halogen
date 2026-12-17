package halogen

import (
	"go.laravel.com/auth"
	"go.laravel.com/web"

	"halogenhq.dev/halogen/internal/icons"
	"halogenhq.dev/halogen/schema"
)

// screensNavigation adds Screens to the sidebar of whoever may open the saved screens, after the panel's own items,
// with the pinned ones under it: the user's own, and those that others pinned and shared.
func (p *panel) screensNavigation(r *web.Request, base string, groups []schema.NavigationGroup) ([]schema.NavigationGroup, error) {
	if p.screensServe(r) != nil {
		return groups, nil
	}
	found, err := p.ai.screens.List(r, auth.ID(r), p.conversationPlace(r))
	if err != nil {
		return nil, err
	}
	url := base + "/screens"
	item := schema.NavigationItem{Label: p.trans(r, "screens.title", nil), URL: url, ActivePattern: url + "*", Icon: schema.IconLayoutDashboard}
	for _, saved := range found {
		if saved.Pinned {
			screen := p.screenURL(r, saved.ID)
			item.Children = append(item.Children, schema.NavigationItem{Label: saved.Title, URL: screen, ActivePattern: screen + "*"})
		}
	}
	if len(groups) == 0 || groups[0].Label != nil {
		groups = append([]schema.NavigationGroup{{Items: []schema.NavigationItem{}}}, groups...)
	}
	groups[0].Items = append(groups[0].Items, item)
	groups[0].IconNodes = icons.Of(groups[0])

	return groups, nil
}
