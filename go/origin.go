package halogen

import (
	"context"
	"encoding/hex"
	"errors"
	"fmt"
	"net/http"
	"net/url"
	"path"
	"reflect"
	"strings"

	"go.laravel.com/auth"
	"go.laravel.com/lang"
	"go.laravel.com/queue"
	"go.laravel.com/web"
	"go.laravel.com/workflow"

	"halogenhq.dev/halogen/i18n"
	"halogenhq.dev/halogen/internal/bind"
	"halogenhq.dev/halogen/internal/files"
	"halogenhq.dev/halogen/internal/localize"
	"halogenhq.dev/halogen/internal/names"
)

// A run's jobs, callbacks and workflow steps write their messages in the locale of the request that started it.
// Laravel's queue carries that locale too, but its fake runs a job without its payload, in APP_LOCALE.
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

func originOf(ctx context.Context, p *panel, slug string) origin {
	at := origin{
		Panel:            p.id,
		Resource:         slug,
		Owner:            auth.ID(ctx),
		Locale:           i18n.Locale(ctx),
		Timezone:         i18n.Timezone(ctx).String(),
		FormattingLocale: i18n.FormattingLocale(ctx),
	}
	if tenant, ok := tenantOf(ctx); ok {
		at.Tenant, at.TenantKey = tenant.Segment, fmt.Sprint(tenant.Key)
	}

	return at
}

func (r *resource) originAt(req *web.Request, p *panel) origin {
	if r.relation == nil || r.relation.at.Relation == "" {
		return resourceOrigin(req, p, r)
	}
	at := originOf(req, p, r.relation.at.Resource)
	at.Parent, at.Record, at.Relation = r.relation.at.Parent, r.relation.at.Record, r.relation.at.Relation

	return at
}

// The place of what the list itself writes, such as an export of a lens, while what runs on its records is the
// resource's.
func (r *resource) listOrigin(req *web.Request, p *panel) origin {
	at := r.originAt(req, p)
	if r.lens != nil {
		at.Resource = r.listPath()
	}

	return at
}

// Two requests of one place may differ in their locale.
func (o origin) withoutLocale() origin {
	o.Locale, o.Timezone, o.FormattingLocale = "", "", ""

	return o
}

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

// The list's path under the panel's and its tenant's, by the rule that the Rust implementation's follows too.
func (o origin) list() string {
	list := o.Resource
	if o.Parent != "" {
		list = path.Dir(o.Resource) + "/" + pathSegment(o.Parent) + "/" + path.Base(o.Resource)
	}
	if o.Relation != "" {
		list += "/" + pathSegment(o.Record) + "/relations/" + o.Relation
	}

	return list
}

// Every character but RFC 3986's unreserved ones is escaped, which url.PathEscape leaves some of.
func pathSegment(key string) string {
	return strings.ReplaceAll(url.QueryEscape(key), "+", "%20")
}

func (o origin) batchName(kind string, action ...string) string {
	parts := []string{"halogen", kind, o.Resource}
	if o.Relation != "" {
		parts = append(parts, o.Relation)
	}

	return names.Stored(strings.Join(append(parts, action...), "."))
}

// The path under the user's directory keeps a download through another panel or tenant from finding the file.
func (o origin) directory() string {
	return filesDirectory + "/" + files.Owner(o.Owner) + "/" + o.path()
}

func panelDirectory(id, key string) string {
	return hex.EncodeToString([]byte(id + " " + key))
}

// A panel's ID has no space, which ends it in the directory's name.
func isPanelDirectory(name, id string) bool {
	decoded, err := hex.DecodeString(name)

	return err == nil && strings.HasPrefix(string(decoded), id+" ")
}

func (o origin) fileName() string {
	if o.Relation != "" {
		return o.Relation
	}

	return path.Base(o.Resource)
}

// The tenant is the origin's, since a user whom it no longer admits is still told how their import went.
func (o origin) routeParams(params ...any) []any {
	if o.Relation != "" {
		params = append([]any{"record", o.Record, "relation", o.Relation}, params...)
	}
	if o.Parent != "" {
		params = append([]any{"parent", o.Parent}, params...)
	}
	if o.Tenant != "" {
		params = append([]any{"tenant", o.Tenant}, params...)
	}

	return params
}

func (o origin) enter(ctx context.Context) context.Context {
	ctx = lang.WithLocale(ctx, o.Locale)
	if zone, err := i18n.LoadZone(o.Timezone); err == nil {
		ctx = localize.WithTimezone(ctx, zone)
	}
	if o.FormattingLocale != "" {
		ctx = localize.WithFormattingLocale(ctx, o.FormattingLocale)
	}

	return ctx
}

// The user is restored even when the panel no longer admits them, as a failure still has to tell them.
func restoreRequest(ctx context.Context, at origin, user auth.Authenticatable) (*panel, *web.Request, error) {
	if user == nil {
		return nil, nil, auth.DenyAsNotFound()
	}
	p, err := panelFor(ctx, at.Panel, reflect.TypeOf(user).Elem())
	if err != nil {
		return nil, nil, err
	}
	request, err := http.NewRequestWithContext(p.users.With(ctx, user), http.MethodGet, "/", nil)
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

	resolved = p.languages.carry(resolved)

	// As the panel's middleware does, whose content locales name an export's and an import's columns of a translatable
	// field.
	return p, req.WithContext(context.WithValue(p.forms(resolved, ""), panelKey{}, p)), nil
}

func (p *panel) admitAgain(req *web.Request, user auth.Authenticatable) (context.Context, error) {
	ctx := req.Context()
	if err := p.access.Check(ctx); err != nil {
		return nil, err
	}
	if p.tenancy != nil {
		tenant, err := p.tenancy.identify(req, user)
		if err != nil {
			return nil, err
		}
		ctx = p.withTenant(ctx, tenant)
	}

	return ctx, nil
}

func restore(ctx context.Context, at origin, user auth.Authenticatable) (*panel, *resource, *web.Request, error) {
	p, req, err := restoreRequest(ctx, at, user)
	if err != nil {
		return nil, nil, nil, err
	}
	resource := p.transferResource(at)
	if at.Relation != "" {
		resource, _ = p.managerTransfers(at)
	}
	if resource == nil {
		return nil, nil, nil, fmt.Errorf("halogen: the %s panel has no %s resource that exports or imports", at.Panel, at.Resource)
	}

	return p, resource, req, nil
}

// The panel must admit the user still, and they may have lost the tenant since.
func resume(ctx context.Context, at origin, user auth.Authenticatable, transfer bind.Builtin) (*panel, *resource, context.Context, error) {
	p, resource, req, err := restore(ctx, at, user)
	if err != nil {
		return nil, nil, nil, err
	}
	if ctx, err = p.admitAgain(req, user); err != nil {
		return nil, nil, nil, err
	}
	if at.Parent != "" || at.Relation != "" {
		pages := &resourcePages{panel: p, resource: p.transferResource(at)}
		if resource, err = pages.resolveTransfer(req.WithContext(ctx), at.Relation, transfer); err != nil {
			return nil, nil, nil, err
		}
	}

	return p, resource, ctx, nil
}

// No retry gets past a denial or a missing record.
func isPermanent(err error) bool {
	if _, ok := errors.AsType[*auth.Denial](err); ok {
		return true
	}
	status := web.StatusOf(err)

	return err != nil && status >= 400 && status < 500
}

func jobError(err error) error {
	if isPermanent(err) {
		return queue.Fail(err)
	}

	return err
}

func stepError(err error) error {
	if isPermanent(err) {
		return workflow.Fatal(err)
	}

	return err
}
