package halogen

import (
	"context"
	"fmt"
	"reflect"
	"sync"

	laravel "go.laravel.com"
	"go.laravel.com/auth"

	"halogenhq.dev/halogen/i18n"
	"halogenhq.dev/halogen/internal/accountflows"
	"halogenhq.dev/halogen/internal/bind"
	"halogenhq.dev/halogen/internal/users"
)

// A viewer is whom a table or a schema answers: all that Halogen puts on a context for the functions that shape one. A
// request has one, and a job that delivers to several users one for each.
type viewer struct {
	user, panel, developmentCall         any
	guest                                bool
	tenant, locale, formatting, timezone string
	defaults                             bind.FormDefaults
}

func viewerOf(ctx context.Context, source users.Users) viewer {
	v := viewer{
		panel:           ctx.Value(panelKey{}),
		developmentCall: ctx.Value(developmentCallKey{}),
		guest:           accountflows.IsGuest(ctx),
		locale:          i18n.Locale(ctx),
		formatting:      i18n.FormattingLocale(ctx),
		timezone:        i18n.Timezone(ctx).String(),
		defaults:        bind.FormDefaultsOf(ctx),
	}
	if auth.ID(ctx) != "" {
		v.user = viewingUser(ctx, source.Current(ctx))
	}
	if tenant, ok := tenantOf(ctx); ok {
		v.tenant = fmt.Sprint(tenant.Model, "/", tenant.Segment, "/", tenant.Key)
	}

	return v
}

// viewingUser is the first of the copies of user that the guard gave, one for each call, while they all hold the same. A
// user whose attributes the request changed since is another viewer. They are compared whole, as a function may read a
// column that the user's JSON leaves out.
func viewingUser(ctx context.Context, user auth.Authenticatable) auth.Authenticatable {
	known, err := viewingUsers(ctx)
	if err != nil {
		return user
	}
	known.mu.Lock()
	defer known.mu.Unlock()
	id := user.AuthIdentifier()
	for _, seen := range known.byID[id] {
		if reflect.DeepEqual(seen, user) {
			return seen
		}
	}
	known.byID[id] = append(known.byID[id], user)

	return user
}

type knownUsers struct {
	mu   sync.Mutex
	byID map[string][]auth.Authenticatable
}

var viewingUsers = laravel.Once(func(context.Context) (*knownUsers, error) {
	return &knownUsers{byID: map[string][]auth.Authenticatable{}}, nil
})
