package tenant

import (
	"slices"
	"strings"
)

// SwitchPath returns the path that the tenant menu's other tenants lead to:
// the page that the request's route, whose pattern is uri, shows at path,
// without the tenant's segment and up to its first parameter, which names a
// record, as /posts for a post's edit page, so that the other tenant shows
// its counterpart. With a tenant domain, the tenant is in the host and the
// page's path follows the panel's own, panelPath; without one, it follows
// the route's {tenant}.
func SwitchPath(uri, path, panelPath string, domain bool) string {
	pattern := strings.Split(uri, "/")
	segments := strings.Split(path, "/")
	start := 0
	if domain {
		start = len(strings.Split(strings.TrimRight(panelPath, "/"), "/"))
	} else {
		tenant := slices.IndexFunc(pattern, func(part string) bool { return strings.HasPrefix(part, "{tenant") })
		if tenant < 0 {
			return ""
		}
		start = tenant + 1
	}
	var kept strings.Builder
	for i := start; i < len(pattern) && i < len(segments); i++ {
		part := pattern[i]
		if part == "" || strings.HasPrefix(part, "{") {
			break
		}
		kept.WriteString("/" + segments[i])
	}

	return kept.String()
}
