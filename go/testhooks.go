package halogen

import (
	"context"
	"fmt"

	"halogenhq.dev/halogen/internal/testhook"
)

// hookedPanel is a panel, of any user type, as the test hooks read it.
type hookedPanel interface {
	isolationTargets(resource anyResource) testhook.IsolationTargets
	writeImportRow(ctx context.Context, tenant, resource string, user any, headers, cells []string, mapping map[string]string) (bool, string, error)
	installedPlugins() []testhook.InstalledPlugin
}

func init() {
	testhook.ResourceOf = func(value any) (testhook.Resource, bool) {
		resource, ok := runtimeOf(value)
		if !ok {
			return testhook.Resource{}, false
		}

		return testhook.Resource{
			Boot:               resource.boot,
			Declared:           resource.declaredFor,
			Query:              resource.tableQuery,
			Attributes:         resource.attributes,
			IsSimple:           resource.isSimple,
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
		found, err := registeredPanel(ctx, panel)
		if err != nil {
			return testhook.IsolationTargets{}, err
		}
		p, ok := found.(hookedPanel)
		resource, isResource := runtimeOf(value)
		if !ok || !isResource {
			return testhook.IsolationTargets{}, fmt.Errorf("halogen: %T isn't a resource of the %s panel", value, panel)
		}

		return p.isolationTargets(resource), nil
	}
	testhook.ImportRow = func(ctx context.Context, panel, tenant, resource string, user any, headers, cells []string, mapping map[string]string) (bool, string, error) {
		found, err := registeredPanel(ctx, panel)
		if err != nil {
			return false, "", err
		}
		p, ok := found.(hookedPanel)
		if !ok {
			return false, "", fmt.Errorf("halogen: the %s panel imports nothing", panel)
		}

		return p.writeImportRow(ctx, tenant, resource, user, headers, cells, mapping)
	}
	testhook.InstalledPlugins = func(panel any) []testhook.InstalledPlugin {
		p, ok := panel.(hookedPanel)
		if !ok {
			return nil
		}

		return p.installedPlugins()
	}
}
