package halogen

import (
	"encoding/json/v2"
	"strconv"

	"go.laravel.com/auth"
	"go.laravel.com/inertia"
	"go.laravel.com/urls"
	"go.laravel.com/web"

	"halogenhq.dev/halogen/i18n"
	"halogenhq.dev/halogen/schema"
)

// share returns the props that every page of the panel shares: the user,
// the panel and the catalog of the request's locale, which the browser keeps
// from page to page until the locale or one of its messages changes. The
// user's data goes only to a user whom the panel lets in, since a denied
// user's error page shares these props too.
func (p *Panel[U]) share(r *web.Request) (inertia.Props, error) {
	logged := auth.User[U](r)
	var user *schema.PanelUser
	member := false
	if logged != nil {
		allowed, err := isAllowed(auth.Authorize(r, p.access))
		if err != nil {
			return nil, err
		}
		member = allowed
	}
	if member {
		panelUser, err := p.panelUser(logged)
		if err != nil {
			return nil, err
		}
		user = &panelUser
	}
	panel, err := p.panel(r, member)
	if err != nil {
		return nil, err
	}
	if logged == nil {
		panel.LoginURL = new(urls.To(r, p.path+"/login"))
	}
	catalog := p.languages.catalog(r)

	return inertia.Props{
		"auth":         schema.Auth{User: user},
		"panel":        panel,
		"translations": inertia.Once(catalog.messages).As(catalog.key),
	}, nil
}

// panel returns the panel's configuration as the user sees it, with the
// resources that a member may list in its navigation and those whose
// records they may create, which the command palette offers Create for:
// the create page, or a simple resource's list with its create modal open.
// In a panel with
// tenants, a member's path and navigation are under the tenant that the
// request's URL names, as /admin/forge. The tenant's own route
// identifies it after the shared props, so a URL under a tenant that the
// member doesn't belong to answers 404 before its page shows them.
func (p *Panel[U]) panel(r *web.Request, member bool) (schema.Panel, error) {
	panel := schema.Panel{
		BrandName:        p.brandName,
		Density:          schema.DensityComfortable,
		FormattingLocale: i18n.FormattingLocale(r),
		Locale:           i18n.Locale(r),
		LoginField:       p.loginField,
		Path:             p.path,
		Timezone:         i18n.Timezone(r).String(),
	}
	if !member {
		return panel, nil
	}
	base := p.path
	if segment := r.PathValue("tenant"); p.tenancy != nil && segment != "" {
		// The renderer builds the URLs of the tenant's pages on the path.
		base += "/" + segment
		panel.Path = base
	} else if p.tenancy != nil {
		// Outside a tenant, a member has no resources to open yet.
		return panel, nil
	}
	var items []schema.NavigationItem
	for _, resource := range p.resources {
		allowed, err := isAllowed(resource.AuthorizeViewAny(r))
		if err != nil {
			return schema.Panel{}, err
		}
		if allowed {
			items = append(items, resource.NavigationItem(base))
		}
		creates, err := isAllowed(resource.AuthorizeCreate(r))
		if err != nil {
			return schema.Panel{}, err
		}
		if creates {
			labels := resource.Labels()
			url := base + "/" + labels.Slug + "/create"
			if resource.IsSimple() {
				url = base + "/" + labels.Slug + "?create=1"
			}
			panel.CreatableResources = append(panel.CreatableResources, schema.CreatableResource{
				ModelLabel: labels.ModelLabel,
				URL:        url,
			})
		}
	}
	panel.Navigation = []schema.NavigationGroup{{Items: items}}

	return panel, nil
}

// panelUser returns what the panel shows of user: their ID, the name that
// the panel's UserNameFunc gives, or else their name attribute, or else
// their login, and their email and avatar_url attributes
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
	if p.userName != nil {
		name = p.userName(user)
	} else if named := text("name"); named != nil {
		name = *named
	} else if login := text(p.loginField); login != nil {
		name = *login
	}

	return schema.PanelUser{ID: id, Name: name, Email: text("email"), AvatarURL: text("avatar_url")}, nil
}
