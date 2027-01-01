package halogen

import (
	"encoding/json/v2"
	"errors"
	"fmt"
	"maps"
	"net/http"
	"net/url"
	"slices"
	"strings"

	"go.laravel.com/validation"
	"go.laravel.com/web"

	"halogenhq.dev/halogen/ai"
	"halogenhq.dev/halogen/internal/bind"
	"halogenhq.dev/halogen/internal/etag"
	"halogenhq.dev/halogen/internal/httpapi"
)

// A program revalidates a record it read before it uses it again.
const apiCacheControl = "private, no-cache"

// apiCall is a request for one operation of a resource, which its exposure, the credential's scope and the panel's
// policy let through.
type apiCall struct {
	panel  *panel
	caller *caller
	place  apiPlace
	exposed
}

// A nested resource's parent is reached first, through its scope and its View, so that a record under another parent
// is a 404. An operation that the resource's access doesn't open has no route, so it is a 404 too.
func (p *panel) apiCallOf(r *web.Request, place apiPlace, kind bind.OperationKind, action string) (*apiCall, *web.Response) {
	caller := apiCallerOf(r)
	if caller == nil {
		return nil, web.Abort(http.StatusUnauthorized)
	}
	resource := place.resource
	if resource.parent() != nil {
		bound, err := resource.nestUnder(r, p.base(r), place.parentKey)
		if err != nil {
			return nil, web.Fail(err)
		}
		resource = bound
	}
	decided, err := can(r, caller, resource, through(bind.InterfaceAPI, kind, action), nil)
	if err != nil {
		return nil, web.Fail(err)
	}
	switch decided.kind {
	case closed:
		return nil, web.Abort(http.StatusNotFound)
	case insufficientScope:
		return nil, p.insufficientScope(r, decided.scope)
	case denied:
		return nil, web.Fail(decided.denial)
	}

	call := &apiCall{panel: p, caller: caller, place: place, exposed: exposed{panel: p, resource: resource, at: bind.InterfaceAPI, caller: caller}}
	call.address = func(key string) string { return call.recordURL(r, key) }

	return call, nil
}

// RFC 6750, section 3.1.
func (p *panel) insufficientScope(r *web.Request, scope ai.ResourceScope) *web.Response {
	challenge := fmt.Sprintf("Bearer error=%q, scope=%q, resource_metadata=%q", "insufficient_scope", scope.String(), p.apiMetadataURL(r))

	return web.Fail(&web.Error{
		Status:  http.StatusForbidden,
		Message: fmt.Sprintf("The credential doesn't grant `%s`: ask for a token that does.", scope),
		Header:  http.Header{"WWW-Authenticate": {challenge}},
	})
}

// The URL of a record under the API, beside its parent's key for a nested resource.
func (c *apiCall) recordURL(r *web.Request, key string) string {
	path := c.panel.apiRoot(r)
	if parent := c.place.resource.parent(); parent != nil {
		path += "/" + parent.labels.Slug + "/" + url.PathEscape(c.place.parentKey)
	}

	return r.Root() + path + "/" + c.place.resource.labels.Slug + "/" + url.PathEscape(key)
}

func (p *panel) apiCollection(r *web.Request, place apiPlace) *web.Response {
	switch r.Method {
	case http.MethodGet, http.MethodHead:
		return p.apiIndex(r, place)
	case http.MethodPost:
		return p.apiStore(r, place)
	}

	return methodNotAllowed("GET, HEAD, POST")
}

func (p *panel) apiRecord(r *web.Request, place apiPlace, key string) *web.Response {
	switch r.Method {
	case http.MethodGet, http.MethodHead:
		return p.apiShow(r, place, key)
	case http.MethodPatch:
		return p.apiUpdate(r, place, key)
	case http.MethodDelete:
		return p.apiDestroy(r, place, key)
	}

	return methodNotAllowed("GET, HEAD, PATCH, DELETE")
}

// An invalid query names its parameter, since no JSON Pointer locates a query string.
func (p *panel) apiIndex(r *web.Request, place apiPlace) *web.Response {
	call, refused := p.apiCallOf(r, place, bind.OperationList, "")
	if refused != nil {
		return refused
	}
	if unknown := unknownParameters(r.URL.Query()); len(unknown) > 0 {
		return httpapi.Respond(httpapi.InvalidQuery(&web.InputError{Fields: unknown}), nil)
	}
	page, err := call.page(r)
	if invalid, ok := errors.AsType[*web.InputError](err); ok {
		return httpapi.Respond(httpapi.InvalidQuery(invalid), nil)
	}
	if err != nil {
		return web.Fail(err)
	}

	return web.JSON(page).WithHeader("Cache-Control", apiCacheControl)
}

// A list that dropped a parameter would answer with more records than the program asked for.
func unknownParameters(asked url.Values) validation.Errors {
	var invalid validation.Errors
	for _, name := range slices.Sorted(maps.Keys(asked)) {
		switch name {
		case "cursor", "group", "lens", "locale", "page", "per_page", "search", "sort", "summaries", "tab":
		case "filter":
			invalid.Add("filters", "The filters are an object of values by name.")
		default:
			if !strings.HasPrefix(name, "filter[") {
				invalid.Add(name, fmt.Sprintf("These records' list has no parameter `%s`.", name))
			}
		}
	}

	return invalid
}

// An If-None-Match that names the record's version is a 304 (RFC 9110, section 13.1.2).
func (p *panel) apiShow(r *web.Request, place apiPlace, key string) *web.Response {
	call, refused := p.apiCallOf(r, place, bind.OperationRead, "")
	if refused != nil {
		return refused
	}
	record, err := call.read(r, key)
	if err != nil {
		return web.Fail(err)
	}
	if record.etag != "" && etag.NoneMatchFails(r.Header.Get("If-None-Match"), record.etag) {
		return web.NoContent().WithStatus(http.StatusNotModified).WithHeader("ETag", record.etag).WithHeader("Cache-Control", apiCacheControl)
	}

	return recordAnswer(http.StatusOK, record)
}

func recordAnswer(status int, record exposedRecord) *web.Response {
	answer := web.JSON(record.attributes).WithStatus(status).WithHeader("Cache-Control", apiCacheControl)
	if record.etag == "" {
		return answer
	}

	return answer.WithHeader("ETag", record.etag)
}

// A record that the save moved out of what the user may read, or that the credential doesn't read, answers with no
// body.
func (c *apiCall) reread(r *web.Request, status int, key string) *web.Response {
	unread := web.NoContent()
	if status != http.StatusOK {
		unread = unread.WithStatus(status)
	}
	if !c.reads() {
		return unread
	}
	record, err := c.read(r, key)
	switch web.StatusOf(err) {
	case http.StatusForbidden, http.StatusNotFound:
		return unread
	}
	if err != nil {
		return web.Fail(err)
	}

	return recordAnswer(status, record)
}

func (p *panel) apiStore(r *web.Request, place apiPlace) *web.Response {
	call, refused := p.apiCallOf(r, place, bind.OperationCreate, "")
	if refused != nil {
		return refused
	}
	body, err := requestJSON(r)
	if err != nil {
		return web.Fail(err)
	}
	record, err := call.create(r, body, nil)
	if err != nil {
		return web.Fail(err)
	}
	key, err := call.resource.routeKeyOf(record)
	if err != nil {
		return web.Fail(err)
	}

	return call.reread(r, http.StatusCreated, key).WithHeader("Location", call.recordURL(r, key))
}

// precondition is the version that a write's If-Match names, of the version that the record's edit page carries: none
// for a resource that compares no version, and a 428 for a write that names none. A version that the record no longer
// has is stale.
func (c *apiCall) precondition(r *web.Request, record any) (version string, stale bool, err error) {
	if c.resource.withoutVersionCheck {
		return "", false, nil
	}
	header := r.Header.Get("If-Match")
	if header == "" {
		return "", false, httpapi.PreconditionRequired()
	}
	key, err := c.resource.routeKeyOf(record)
	if err != nil {
		return "", false, err
	}
	current, err := c.resource.formVersion(r, record)
	if err != nil {
		return "", false, err
	}
	sent, ok := etag.ParseIfMatch(header).VersionOf(key, current)
	if !ok || sent.String() != current.String() {
		return "", true, nil
	}

	return current.String(), false, nil
}

// The 412 of a write over a version that changed, with the record as the user may read it now, or with its ETag alone
// for a credential that doesn't read it.
func (c *apiCall) stale(r *web.Request, key string) *web.Response {
	record, err := c.read(r, key)
	if err != nil {
		return web.Fail(err)
	}
	if !c.reads() {
		return httpapi.PreconditionFailed(nil, record.etag)
	}
	encoded, err := json.Marshal(record.attributes)
	if err != nil {
		return web.Fail(err)
	}

	return httpapi.PreconditionFailed(encoded, record.etag)
}

// If-Match: * names the version that the record has as the write reads it, as RFC 9110 has it.
func (p *panel) apiUpdate(r *web.Request, place apiPlace, key string) *web.Response {
	call, refused := p.apiCallOf(r, place, bind.OperationUpdate, "")
	if refused != nil {
		return refused
	}
	record, err := call.resource.find(call.within(r), key)
	if err != nil {
		return web.Fail(err)
	}
	version, stale, err := call.precondition(r, record)
	if err != nil {
		return web.Fail(err)
	}
	if stale {
		return call.stale(r, key)
	}
	body, err := requestJSON(r)
	if err != nil {
		return web.Fail(err)
	}
	err = call.update(r, record, body, version, nil)
	if _, conflict := errors.AsType[*conflictError](err); conflict {
		return call.stale(r, key)
	}
	if err != nil {
		return web.Fail(err)
	}
	routeKey, err := call.resource.routeKeyOf(record)
	if err != nil {
		return web.Fail(err)
	}

	return call.reread(r, http.StatusOK, routeKey)
}

// The delete compares If-Match's version again on the record that it locks, unless it is *.
func (p *panel) apiDestroy(r *web.Request, place apiPlace, key string) *web.Response {
	call, refused := p.apiCallOf(r, place, bind.OperationDelete, "")
	if refused != nil {
		return refused
	}
	record, err := call.resource.find(r, key)
	if err != nil {
		return web.Fail(err)
	}
	version, stale, err := call.precondition(r, record)
	if err != nil {
		return web.Fail(err)
	}
	if stale {
		return call.stale(r, key)
	}
	if etag.ParseIfMatch(r.Header.Get("If-Match")).Any {
		version = ""
	}
	if err := call.delete(r, record, version); errors.Is(err, errStale) {
		return call.stale(r, key)
	} else if err != nil {
		return web.Fail(err)
	}

	return web.NoContent()
}
