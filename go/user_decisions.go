package halogen

import (
	"context"
	"fmt"
	"net/http"

	laravel "go.laravel.com"
	"go.laravel.com/auth"
	"go.laravel.com/web"
)

type onlyReadsKey struct{}

// The sidebar, the page and its actions ask the same about a user, so a request that only reads asks it once. A write asks
// each time, as what it wrote may change the answer, such as that of a policy that limits how many records a user has.
func asksOnce(ctx context.Context, r *web.Request) context.Context {
	if r.Method != http.MethodGet && r.Method != http.MethodHead {
		return ctx
	}

	return context.WithValue(ctx, onlyReadsKey{}, true)
}

var userDecisions = laravel.Once(func(context.Context) (*recordDecisions, error) { return newRecordDecisions(), nil })

// A userDecision is what a resource's policy or a page, a pointer, decides about a user and no record. It holds everything
// that the answer depends on beside the database, so that another user, as an impersonated one, and another tenant of the
// same request are asked about on their own.
type userDecision struct {
	of any
	// The user's ID, as the guard gives each caller a copy of the user, and empty for a guest.
	user   string
	panel  any
	tenant [3]string
}

func decidedOnce(ctx context.Context, of any, user auth.Authenticatable, ability string, decide func() error) error {
	if ctx.Value(onlyReadsKey{}) == nil {
		return decide()
	}
	decisions, err := userDecisions(ctx)
	if err != nil {
		return err
	}
	asked := userDecision{of: of, panel: ctx.Value(panelKey{})}
	if user != nil {
		asked.user = user.AuthIdentifier()
	}
	if tenant, ok := tenantOf(ctx); ok {
		asked.tenant = [3]string{tenant.Model, tenant.Segment, fmt.Sprint(tenant.Key)}
	}

	return decisions.of(asked, ability, decide)
}
