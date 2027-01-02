package halogen

import (
	"context"
	"encoding/json/jsontext"
	"fmt"
	"reflect"
	"strings"

	"go.laravel.com/auth"
	"go.laravel.com/web"

	"halogenhq.dev/halogen/ai"
	"halogenhq.dev/halogen/internal/registry"
	"halogenhq.dev/halogen/internal/stylesheet"
	"halogenhq.dev/halogen/internal/testhook"
	"halogenhq.dev/halogen/schema"
)

func init() {
	testhook.ResourceOf = func(value any) (testhook.Resource, bool) {
		resource, ok := runtimeOf(value)
		if !ok {
			return testhook.Resource{}, false
		}

		return testhook.Resource{
			Boot:     resource.boot,
			Declared: resource.declaredFor,
			Query:    resource.tableQuery,
			Attributes: func(ctx context.Context, record any) (schema.ResourceRecord, error) {
				return resource.attributes(ctx, pageReader, record)
			},
			IsSimple: resource.isSimple,
			Pages: func() testhook.Pages {
				return testhook.Pages{Create: !resource.pages.withoutCreate, View: !resource.pages.withoutView, Edit: resource.hasEditPage()}
			},
			Parent:             func() (string, bool) { labels, ok := resource.parentLabels(); return labels.Slug, ok },
			RouteKey:           resource.routeKeyOf,
			RecordKey:          resource.recordKeyOf,
			AuthorizeViewAny:   resource.authorizeViewAny,
			AuthorizeCreate:    resource.authorizeCreate,
			Authorize:          resource.authorize,
			DefaultFuncColumns: resource.defaultFuncColumns,
		}, true
	}
	testhook.TenantIsolationTargets = func(ctx context.Context, panel string, value any) (testhook.IsolationTargets, error) {
		p, err := registeredPanel(ctx, panel)
		if err != nil {
			return testhook.IsolationTargets{}, err
		}
		resource, ok := runtimeOf(value)
		if !ok {
			return testhook.IsolationTargets{}, fmt.Errorf("halogen: %T isn't a resource of the %s panel", value, panel)
		}

		return p.isolationTargets(resource), nil
	}
	testhook.DeclaredActions = func(r *web.Request) map[string][]string {
		for _, registered := range registry.From(r).All() {
			if p, ok := registered.(*panel); ok && r.RouteIs("halogen."+p.id+".*") {
				return p.declaredActions()
			}
		}

		return nil
	}
	testhook.ImportRow = func(ctx context.Context, panel, tenant, resource string, user any, headers, cells []string, mapping map[string]string, options any) (bool, string, error) {
		p, err := registeredPanel(ctx, panel)
		if err != nil {
			return false, "", err
		}

		return p.writeImportRow(ctx, tenant, resource, user, headers, cells, mapping, options)
	}
	testhook.CreateAccessToken = func(ctx context.Context, panel, user string, token ai.TokenOptions) (ai.CreatedAccessToken, error) {
		p, err := registeredPanel(ctx, panel)
		if err != nil {
			return ai.CreatedAccessToken{}, err
		}
		if p.ai.tokens == nil {
			return ai.CreatedAccessToken{}, fmt.Errorf(`halogen: the %s panel keeps no personal access tokens: add AccessTokens(ai.NewAccessTokens("halogen_access_tokens"))`, panel)
		}

		return p.ai.tokens.Create(ctx, p.channelPath(), user, token)
	}
	testhook.ResolveScreen = func(ctx context.Context, panel, tenant string, user any, screen jsontext.Value) (schema.ScreenView, []testhook.ScreenFault, error) {
		viewer, ok := user.(auth.Authenticatable)
		if !ok {
			return schema.ScreenView{}, nil, fmt.Errorf("halogen: %T isn't a panel's user", user)
		}
		p, req, err := restoreRequest(ctx, origin{Panel: panel, Tenant: tenant}, viewer)
		if err != nil {
			return schema.ScreenView{}, nil, err
		}
		admitted, err := p.admitAgain(req, viewer)
		if err != nil {
			return schema.ScreenView{}, nil, err
		}
		req = req.WithContext(admitted)

		return p.resolvedScreen(req, screen)
	}
	testhook.APIActionPath = func(ctx context.Context, panel string, action reflect.Type) (string, error) {
		p, err := registeredPanel(ctx, panel)
		if err != nil {
			return "", err
		}

		return p.apiActionPath(action)
	}
	testhook.InstalledPlugins = func(value any) []testhook.InstalledPlugin {
		p, ok := engineOf(value).(*panel)
		if !ok {
			return nil
		}

		return p.installedPlugins()
	}
	testhook.IconSetOf = func(value any) testhook.IconSet {
		set := value.(*IconSet)

		return testhook.IconSet{ID: set.id, Drawings: set.drawings, Icons: set.icons}
	}
	testhook.ThemeOf = func(value any) testhook.Theme {
		theme := value.(*Theme)
		read := testhook.Theme{ID: theme.id, Contract: theme.contract}
		read.Stylesheets, read.Problems = theme.read(nil)
		if theme.colors != nil {
			for _, problem := range theme.colors.problems {
				read.Problems = append(read.Problems, "its colors: "+problem.Error())
			}
			read.Light, read.Dark = tokensOf(theme.colors, false), tokensOf(theme.colors, true)
		}

		return read
	}
}

func (p *panel) declaredActions() map[string][]string {
	list := p.listAbilities()
	for resource, added := range p.additions {
		list.slug = resource.Labels().Slug
		for _, items := range added.actions {
			list.actions(items)
		}
	}

	return list.actionNames
}

func tokensOf(colors *Colors, dark bool) []stylesheet.Declaration {
	var tokens []stylesheet.Declaration
	for _, declaration := range colors.declarations(dark) {
		name, value, _ := strings.Cut(declaration, ":")
		tokens = append(tokens, stylesheet.Declaration{Name: name, Value: value})
	}

	return tokens
}
