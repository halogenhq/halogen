package redirects

import (
	"context"
	"net/url"
	"strings"

	"go.laravel.com/db"
	"go.laravel.com/model"
	"go.laravel.com/web"
)

// Answer returns the redirect of the address that r asks for, for a website
// that has no page there. It is nil when the address has none, or one that
// leads in a circle or to another website.
func Answer(r *web.Request) (*web.Response, error) {
	path := PathOf(r.URL.EscapedPath())
	redirect, err := redirectFrom(r, path)
	if redirect == nil || err != nil {
		return nil, err
	}
	target, ok := targetOf(redirect.ToPath, r.URL.RawQuery)
	if !ok {
		return nil, nil
	}
	passed := map[string]bool{path: true}
	for next := redirect; next != nil; {
		path = PathOf(next.ToPath)
		if passed[path] {
			return nil, nil
		}
		passed[path] = true
		if next, err = redirectFrom(r, path); err != nil {
			return nil, err
		}
	}

	// A browser that kept a 301 would never see the post take its old headline back.
	return web.Redirect(target).WithStatus(redirect.Status.Code()).WithHeader("Cache-Control", "no-cache"), nil
}

func redirectFrom(ctx context.Context, path string) (*Redirect, error) {
	redirect, err := model.Query[Redirect]().WhereEq("from_path", path).First(ctx)
	switch {
	case db.IsNotFound(err):
		return nil, nil
	case err != nil:
		return nil, err
	}

	return &redirect, nil
}

// With the query string that the reader came with. False for an address that the form refuses.
func targetOf(toPath, query string) (string, bool) {
	// A browser reads // and /\ as another website's address, once it dropped the control characters.
	if !strings.HasPrefix(toPath, "/") || strings.HasPrefix(toPath, "//") || strings.HasPrefix(toPath, `/\`) || hasControl(toPath) {
		return "", false
	}
	address, fragment, hasFragment := strings.Cut(toPath, "#")
	if query != "" {
		separator := "?"
		if strings.Contains(address, "?") {
			separator = "&"
		}
		address += separator + query
	}
	if hasFragment {
		address += "#" + fragment
	}
	var target strings.Builder
	for _, b := range []byte(address) {
		if b > ' ' && b < 0x7f {
			target.WriteByte(b)
		} else {
			target.WriteString(url.PathEscape(string([]byte{b})))
		}
	}

	return target.String(), true
}
