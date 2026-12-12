package halogen

import (
	"context"
	"encoding/hex"
	"errors"
	"fmt"
	"net/http"
	"path"
	"strings"

	"go.laravel.com/auth"
	"go.laravel.com/queue"
	"go.laravel.com/web"
	"go.laravel.com/workflow"

	"halogenhq.dev/halogen/i18n"
	"halogenhq.dev/halogen/internal/bind"
	"halogenhq.dev/halogen/internal/files"
)

// origin is where a run of background work started: the panel, the
// tenant's segment and key, the resource and the user who started it, a
// nested resource's parent record, for a relation manager's the owner
// record's route key and the relation, and
// the locale, the time zone and the formatting locale of the request, which
// the run's jobs, callbacks and workflow steps write their messages in.
type origin struct {
	Panel            string `json:"panel"`
	Tenant           string `json:"tenant,omitzero"`
	TenantKey        string `json:"tenantKey,omitzero"`
	Resource         string `json:"resource"`
	Parent           string `json:"parent,omitzero"`
	Record           string `json:"record,omitzero"`
	Relation         string `json:"relation,omitzero"`
	Owner            string `json:"owner"`
	Locale           string `json:"locale,omitzero"`
	Timezone         string `json:"timezone,omitzero"`
	FormattingLocale string `json:"formattingLocale,omitzero"`
}

// originOf returns the origin of a run that req starts on resource.
func originOf(req *web.Request, p interface{ panelID() string }, slug string) origin {
	at := origin{
		Panel:            p.panelID(),
		Resource:         slug,
		Owner:            auth.ID(req),
		Locale:           i18n.Locale(req),
		Timezone:         i18n.Timezone(req).String(),
		FormattingLocale: i18n.FormattingLocale(req),
	}
	if tenant, ok := tenantOf(req); ok {
		at.Tenant, at.TenantKey = tenant.segment, fmt.Sprint(tenant.key)
	}

	return at
}

// originAt returns the origin of a run that req starts through r: its own
// list, or the relation manager that r's records are bound to.
func (r *Resource[M, U]) originAt(req *web.Request, p *Panel[U]) origin {
	if r.relation == nil || r.relation.at.Relation == "" {
		return resourceOrigin(req, p, r)
	}
	at := originOf(req, p, r.relation.at.Resource)
	at.Parent, at.Record, at.Relation = r.relation.at.Parent, r.relation.at.Record, r.relation.at.Relation

	return at
}

// withoutLocale returns where the run started, without the request's
// locale, which two requests of one place may differ in.
func (o origin) withoutLocale() origin {
	o.Locale, o.Timezone, o.FormattingLocale = "", "", ""

	return o
}

// path names the list or the relation manager that the run started from,
// under one directory of the panel and the tenant: the resource, and a
// relation manager's owner record and relation.
func (o origin) path() string {
	path := panelDirectory(o.Panel, o.TenantKey) + "/" + o.Resource
	if o.Parent != "" {
		path += "/parents/" + hex.EncodeToString([]byte(o.Parent))
	}
	if o.Relation != "" {
		path += "/relations/" + hex.EncodeToString([]byte(o.Record)) + "/" + o.Relation
	}

	return path
}

// directory is where the files that the run's user exports or imports
// through its resource are kept: their own directory, then its path, so
// that a download through another panel, or under another tenant that the
// user may still reach, finds nothing.
func (o origin) directory() string {
	return filesDirectory + "/" + files.Owner(o.Owner) + "/" + o.path()
}

// panelDirectory names the directory, under a user's, of their runs in the
// panel id under the tenant whose key is key.
func panelDirectory(id, key string) string {
	return hex.EncodeToString([]byte(id + " " + key))
}

// isPanelDirectory reports whether name, a directory under a user's, holds
// their runs in the panel id, under any tenant. A panel's ID has no space.
func isPanelDirectory(name, id string) bool {
	decoded, err := hex.DecodeString(name)

	return err == nil && strings.HasPrefix(string(decoded), id+" ")
}

// fileName returns the name that the run's files download under, before
// their extension: the resource's slug, a nested resource's own segment,
// or the relation manager's relation.
func (o origin) fileName(slug string) string {
	if o.Relation != "" {
		return o.Relation
	}
	if o.Parent != "" {
		return path.Base(slug)
	}

	return slug
}

// routeParams returns params, the parameters of a route of the run's list
// or relation manager, after the tenant's, the parent record's, and the
// owner record's and the relation's.
func (o origin) routeParams(ctx context.Context, params ...any) []any {
	if o.Relation != "" {
		params = append([]any{"record", o.Record, "relation", o.Relation}, params...)
	}
	if o.Parent != "" {
		params = append([]any{"parent", o.Parent}, params...)
	}

	return routeParams(ctx, params...)
}

// enter returns ctx with the locale, the time zone and the formatting
// locale of the request that started the run.
func (o origin) enter(ctx context.Context) context.Context {
	ctx = i18n.WithLocale(ctx, o.Locale)
	if zone, err := i18n.LoadZone(o.Timezone); err == nil {
		ctx = i18n.WithTimezone(ctx, zone)
	}
	if o.FormattingLocale != "" {
		ctx = i18n.WithFormattingLocale(ctx, o.FormattingLocale)
	}

	return ctx
}

// restoreRequest returns the panel and a request on ctx as the one that
// started a run had them: the panel, the user and their locale, whether the
// panel admits the user still or not, as a run's failure needs them to tell
// the user. A run without the request's locale, such as a row that
// ImportRow writes, takes the one that the panel chooses for the user.
func restoreRequest[U auth.Authenticatable](ctx context.Context, at origin, user *U) (*Panel[U], *web.Request, error) {
	if user == nil {
		return nil, nil, auth.DenyAsNotFound()
	}
	p, err := panelFor[U](ctx, at.Panel)
	if err != nil {
		return nil, nil, err
	}
	request, err := http.NewRequestWithContext(auth.WithUser(ctx, user), http.MethodGet, "/", nil)
	if err != nil {
		return nil, nil, err
	}
	req := builtRequest(request)
	req.SetPathValue("tenant", at.Tenant)
	req.SetPathValue("record", at.Record)
	req.SetPathValue("parent", at.Parent)
	resolved := at.enter(req)
	if at.Locale == "" {
		if resolved, err = p.languages.resolve(req, user); err != nil {
			return nil, nil, err
		}
	}

	return p, req.WithContext(context.WithValue(bind.WithFormDefaults(resolved, p.formDefaults), panelKey{}, requestPanel(p))), nil
}

// admitAgain returns req's context once the panel admits its user still and
// they may still access the run's tenant, with the tenant on it.
func (p *Panel[U]) admitAgain(req *web.Request, user *U) (context.Context, error) {
	ctx := req.Context()
	if err := auth.Authorize(ctx, p.access); err != nil {
		return nil, err
	}
	if p.tenancy != nil {
		tenant, err := p.tenancy.identify(req, user)
		if err != nil {
			return nil, err
		}
		ctx = context.WithValue(ctx, tenantKey{}, tenant)
	}

	return ctx, nil
}

// restore returns the panel, the resource and a request on ctx as the one
// that started an export or an import had them, as restoreRequest does.
func restore[U auth.Authenticatable](ctx context.Context, at origin, user *U) (*Panel[U], transfers[U], *web.Request, error) {
	p, req, err := restoreRequest(ctx, at, user)
	if err != nil {
		return nil, nil, nil, err
	}
	resource, ok := p.transferResource(at).(transfers[U])
	if at.Relation != "" {
		resource, ok = p.managerTransfers(at)
	}
	if !ok {
		return nil, nil, nil, fmt.Errorf("halogen: the %s panel has no %s resource that exports or imports", at.Panel, at.Resource)
	}

	return p, resource, req, nil
}

// resume returns the panel, the resource and a context as the request that
// started an export or an import had them, as restore does, with the
// tenant, once the panel admits the user still and they may still access
// the tenant, and a relation manager's bound to its owner record again, as
// the owner's edit page binds it.
func resume[U auth.Authenticatable](ctx context.Context, at origin, user *U) (*Panel[U], transfers[U], context.Context, error) {
	p, resource, req, err := restore(ctx, at, user)
	if err != nil {
		return nil, nil, nil, err
	}
	if ctx, err = p.admitAgain(req, user); err != nil {
		return nil, nil, nil, err
	}
	if at.Parent != "" || at.Relation != "" {
		pages := &resourcePages[U]{panel: p, resource: p.transferResource(at)}
		if resource, err = pages.resolveTransfer(req.WithContext(ctx), at.Relation); err != nil {
			return nil, nil, nil, err
		}
	}

	return p, resource, ctx, nil
}

// isPermanent reports whether err is a denial or a missing record, which no
// retry of background work gets past.
func isPermanent(err error) bool {
	if _, ok := errors.AsType[*auth.Denial](err); ok {
		return true
	}
	status := web.StatusOf(err)

	return err != nil && status >= 400 && status < 500
}

// jobError returns err as a job of background work returns it: a permanent
// error fails the job for good.
func jobError(err error) error {
	if isPermanent(err) {
		return queue.Fail(err)
	}

	return err
}

// stepError returns err as a step of an import's run returns it: a
// permanent error fails the run at once.
func stepError(err error) error {
	if isPermanent(err) {
		return workflow.Fatal(err)
	}

	return err
}
