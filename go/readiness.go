package halogen

import (
	"context"
	"log/slog"
	"net/http"
	"slices"
	"strings"
	"sync"
	"time"

	laravel "go.laravel.com"
	"go.laravel.com/date"
	"go.laravel.com/routing"
	"go.laravel.com/web"

	"halogenhq.dev/halogen/internal/maintenance"
)

const (
	readinessLifetime = 10 * time.Second
	readinessTimeout  = 30 * time.Second
)

// ReadinessRoute answers GET {path}/ready with the checks of halogen:doctor:
// 503 Service Unavailable when a table or a column that the panel reads is
// missing, or its files disk can't be written to, and 204 No Content
// otherwise. The command alone tells what is wrong, and what is only advice.
// A deploy's readiness probe reads it, as often as it likes: the server
// checks at most every ten seconds, and answers with the last result between.
func (p *Panel[U]) ReadinessRoute() *Panel[U] {
	p.engine.readiness = true

	return p
}

// A probe has no session, so the route is outside the panel's stack, and answers only whether the checks pass.
func (p *panel) readinessRoute(route *routing.Router) {
	if !p.readiness {
		return
	}
	probe := &readinessProbe{panel: p}
	route.Get(p.basePath()+"/ready", probe.answer).Name("halogen." + p.id + ".ready").Middleware(web.MiddlewareFunc(maintenance.Report))
}

// A check inspects every resource's table and writes a file, so the server keeps its result for a while.
type readinessProbe struct {
	panel *panel

	mu      sync.Mutex
	isReady bool
	until   time.Time
	// What the log was last told keeps the server from being ready.
	told []string
}

func (p *readinessProbe) answer(r *web.Request) *web.Response {
	if p.check(r.Context()) {
		return web.NoContent()
	}

	return web.NoContent().WithStatus(http.StatusServiceUnavailable)
}

func (p *readinessProbe) check(ctx context.Context) bool {
	// Held through the check, so that the requests that come meanwhile share it.
	p.mu.Lock()
	defer p.mu.Unlock()
	if date.Now(ctx).Before(p.until) {
		return p.isReady
	}
	// The result is every request's, whichever of them goes away.
	checking, cancel := context.WithTimeout(context.WithoutCancel(ctx), readinessTimeout)
	defer cancel()
	report, err := p.panel.checkup(checking, false)
	if err != nil {
		laravel.Report(ctx, err)
	}
	p.isReady = err == nil && report.IsReady()
	if blockers := report.Blockers(); err == nil && !slices.Equal(blockers, p.told) {
		if p.told = blockers; len(blockers) > 0 {
			slog.WarnContext(ctx, "The "+p.panel.id+" panel isn't ready: "+strings.Join(blockers, " "))
		}
	}
	p.until = date.Now(ctx).Add(readinessLifetime)

	return p.isReady
}
