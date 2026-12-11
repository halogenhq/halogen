package halogen

import (
	"context"
	"encoding/json/v2"
	"strconv"

	"go.laravel.com/auth"
	"go.laravel.com/inertia"
	"go.laravel.com/web"

	"halogenhq.dev/halogen/schema"
)

// The panel's locale and time zone, which a panel sets from LG7's locale
// and time zone once Laravel for Go has them: en, and UTC.
const (
	locale   = "en"
	timezone = "UTC"
)

// share returns the props that every page of the panel shares: the user,
// the panel and the catalog of its locale.
func (p *Panel[U]) share(r *web.Request) (inertia.Props, error) {
	var user *schema.PanelUser
	if logged := auth.User[U](r); logged != nil {
		panelUser, err := p.panelUser(logged)
		if err != nil {
			return nil, err
		}
		user = &panelUser
	}
	panel, err := p.panel(r)
	if err != nil {
		return nil, err
	}

	return inertia.Props{
		"auth":         schema.Auth{User: user},
		"panel":        panel,
		"translations": p.translations,
	}, nil
}

// panel returns the panel's configuration as the user sees it, with the
// resources that they may list in its navigation.
func (p *Panel[U]) panel(ctx context.Context) (schema.Panel, error) {
	var items []schema.NavigationItem
	for _, resource := range p.resources {
		allowed, err := isAllowed(resource.AuthorizeViewAny(ctx))
		if err != nil {
			return schema.Panel{}, err
		}
		if allowed {
			items = append(items, resource.NavigationItem(p.path))
		}
	}
	panel := schema.Panel{
		BrandName:        p.brandName,
		Density:          schema.DensityComfortable,
		FormattingLocale: locale,
		Locale:           locale,
		LoginField:       p.loginField,
		Path:             p.path,
		Timezone:         timezone,
		Navigation:       []schema.NavigationGroup{{Items: items}},
	}
	if len(items) > 0 {
		panel.HomeURL = schema.NewNullable(items[0].URL)
	}

	return panel, nil
}

// panelUser returns what the panel shows of user: their ID, their name
// attribute, or else their login, and their email and avatar_url attributes
// when they have them. It carries no more of the user, since page props live
// on in the browser's history.
func (p *Panel[U]) panelUser(user *U) (schema.PanelUser, error) {
	encoded, err := json.Marshal(user)
	if err != nil {
		return schema.PanelUser{}, err
	}
	var attributes map[string]any
	if err := json.Unmarshal(encoded, &attributes); err != nil {
		return schema.PanelUser{}, err
	}
	text := func(key string) *string {
		if value, ok := attributes[key].(string); ok {
			return &value
		}
		return nil
	}

	identifier := (*user).AuthIdentifier()
	id := schema.StringKey(identifier)
	if n, err := strconv.ParseInt(identifier, 10, 64); err == nil {
		id = schema.IntKey(n)
	}
	name := identifier
	if named := text("name"); named != nil {
		name = *named
	} else if login := text(p.loginField); login != nil {
		name = *login
	}

	return schema.PanelUser{ID: id, Name: name, Email: text("email"), AvatarURL: text("avatar_url")}, nil
}
