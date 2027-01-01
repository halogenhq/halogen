package halogen

import (
	"context"
	"encoding/json/jsontext"
	"encoding/json/v2"
	"errors"
	"net/http"
	"strings"

	"go.laravel.com/web"

	"halogenhq.dev/halogen/internal/etag"
	"halogenhq.dev/halogen/schema"
)

// errVersionMissing refuses a write whose request names no version of a record that checks them.
var errVersionMissing = web.Errorf(http.StatusPreconditionRequired, "Precondition Required")

// noVersion is the version that a write compares when its request names none that the record could have, as a weak tag or
// the tag of another record does. No record is at it.
const noVersion = "no version of this record"

// expectedVersion returns the version at which a write runs on the record of key, as its request names it: "" for *, which
// runs at any.
func expectedVersion(named, key string) (string, error) {
	if strings.TrimSpace(named) == "" {
		return "", errVersionMissing
	}
	version, ok := etag.ParseIfMatch(named).VersionOf(key, schema.StoredVersion{})
	if !ok {
		return noVersion, nil
	}

	return version.String(), nil
}

func tagOf(key string, version schema.StoredVersion) (schema.RecordVersion, error) {
	tag, err := etag.Of(key, version)

	return schema.RecordVersion(tag), err
}

// expected returns the version at which a page's write runs on record, as named names it: "", for any, on a resource that
// checks no versions.
func (r *resource) expected(named string, record any) (string, error) {
	if r.withoutVersionCheck {
		return "", nil
	}
	key, err := r.routeKeyOf(record)
	if err != nil {
		return "", err
	}

	return expectedVersion(named, key)
}

// atVersion returns w, the save of record that the page of q sends, at the version that its If-Match names. A validation
// alone needs none.
func (r *resource) atVersion(q *web.Request, record any, w write) (write, error) {
	if w.check != nil {
		return w, nil
	}
	var err error
	w.version, err = r.expected(q.Header.Get("If-Match"), record)

	return w, err
}

// shownAt returns what versionOf gives for record as a page of it carries its version, or nil for a resource that checks
// none.
func (r *resource) shownAt(ctx context.Context, record any, versionOf func(ctx context.Context, record any) (schema.StoredVersion, error)) (jsontext.Value, error) {
	if r.withoutVersionCheck {
		return nil, nil
	}
	version, err := versionOf(ctx, record)
	if err != nil {
		return nil, err
	}
	tag, err := r.tagged(record, version)
	if err != nil {
		return nil, err
	}

	return json.Marshal(tag)
}

// tagged returns version, one of record's, as a page carries it.
func (r *resource) tagged(record any, version schema.StoredVersion) (schema.RecordVersion, error) {
	key, err := r.routeKeyOf(record)
	if err != nil {
		return "", err
	}

	return tagOf(key, version)
}

// A write that names no version changed nothing. Its visit goes back with a toast, and another request gets the message.
func (p *panel) refuseUnversioned(r *web.Request, next web.Next) *web.Response {
	res := next(r)
	if !errors.Is(res.Cause(), errVersionMissing) {
		return res
	}
	message := p.trans(r, "errors.version_missing", nil)
	switch {
	case r.Header.Get("X-Inertia") == "":
		return web.JSON(map[string]string{"message": message}).WithStatus(http.StatusPreconditionRequired)
	case p.errorNotifications.disabled:
		return web.Fail(web.Errorf(http.StatusPreconditionRequired, "%s", message))
	}
	p.errorNotifications.toast(r, http.StatusPreconditionRequired, message).Status(schema.StatusDanger).send(r)

	return web.Back()
}
