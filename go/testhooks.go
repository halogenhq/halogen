package halogen

import (
	"context"
	"fmt"

	"halogenhq.dev/halogen/internal/testhook"
)

func init() {
	testhook.TenantIsolationTargets = func(ctx context.Context, panel string, resource any) (testhook.IsolationTargets, error) {
		found, err := registeredPanel(ctx, panel)
		if err != nil {
			return testhook.IsolationTargets{}, err
		}
		p, ok := found.(interface {
			isolationTargets(resource AnyResource) testhook.IsolationTargets
		})
		of, isResource := resource.(AnyResource)
		if !ok || !isResource {
			return testhook.IsolationTargets{}, fmt.Errorf("halogen: %T isn't a resource of the %s panel", resource, panel)
		}

		return p.isolationTargets(of), nil
	}
	testhook.ImportRow = func(ctx context.Context, panel, tenant, resource string, user any, headers, cells []string, mapping map[string]string) (bool, string, error) {
		found, err := registeredPanel(ctx, panel)
		if err != nil {
			return false, "", err
		}
		p, ok := found.(interface {
			writeImportRow(ctx context.Context, tenant, resource string, user any, headers, cells []string, mapping map[string]string) (bool, string, error)
		})
		if !ok {
			return false, "", fmt.Errorf("halogen: the %s panel imports nothing", panel)
		}

		return p.writeImportRow(ctx, tenant, resource, user, headers, cells, mapping)
	}
	testhook.InstalledPlugins = func(panel any) []testhook.InstalledPlugin {
		p, ok := panel.(interface {
			installedPlugins() []testhook.InstalledPlugin
		})
		if !ok {
			return nil
		}

		return p.installedPlugins()
	}
}
