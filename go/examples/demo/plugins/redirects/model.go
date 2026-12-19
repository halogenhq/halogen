package redirects

import (
	"context"
	"time"

	"go.laravel.com/auth"
	"go.laravel.com/model"

	"halogenhq.dev/halogen/ability"
	"halogenhq.dev/halogen/i18n"
)

// Status is the HTTP status that the website answers an old link with.
type Status string

// The statuses of a redirect.
const (
	// StatusMovedPermanently is 301: search engines move the old link's
	// ranking to the new one.
	StatusMovedPermanently Status = "moved_permanently"
	// StatusPermanentRedirect is 308: as 301, and a form posted to the old
	// link is posted again.
	StatusPermanentRedirect Status = "permanent_redirect"
	// StatusFound is 302: the old link comes back, such as a campaign's.
	StatusFound Status = "found"
)

// In the order that the form offers them.
var statuses = []Status{StatusMovedPermanently, StatusPermanentRedirect, StatusFound}

// Code returns the status code that the website answers with.
func (s Status) Code() int {
	switch s {
	case StatusPermanentRedirect:
		return 308
	case StatusFound:
		return 302
	default:
		return 301
	}
}

// Label returns the status as the panel shows it, such as
// "301 Moved Permanently", in the request's locale.
func (s Status) Label() i18n.Label {
	switch s {
	case StatusPermanentRedirect:
		return Text.Label("redirects.status_308")
	case StatusFound:
		return Text.Label("redirects.status_302")
	default:
		return Text.Label("redirects.status_301")
	}
}

// Redirect is an old link of the website that leads to another, such as a
// post's before its title, and with it its slug, changed. The plugin keeps
// one for each rename, and editors add their own.
type Redirect struct {
	model.Model

	ID int64 `json:"id"`
	// PostID is the key of the post whose old link it is, when a rename made
	// it.
	PostID *int64 `json:"post_id"`
	// FromPath is the old path, such as /posts/rust-in-2026.
	FromPath string `json:"from_path"`
	// ToPath is where it leads, such as /posts/rust-in-2027.
	ToPath    string    `json:"to_path"`
	Status    Status    `json:"status" db:",default"`
	CreatedAt time.Time `json:"created_at"`
	UpdatedAt time.Time `json:"updated_at"`
}

// Who reads and keeps the website's links, by the methods of the host's user
// type U, as RedirectPolicy's abilities. A plugin declares them once, so that
// each is one ability wherever its panel asks it.
type policy[U User] struct {
	viewAny, create ability.Ability[U]
	update, delete  ability.Record[U, Redirect]
}

func newPolicy[U User]() policy[U] {
	keeps := func(ctx context.Context, user *U, _ *Redirect) error { return keepsLinks(ctx, user) }

	return policy[U]{
		viewAny: ability.New("RedirectPolicy", "view_any", readsLinks[U]),
		create:  ability.New("RedirectPolicy", "create", keepsLinks[U]),
		update:  ability.NewRecord("RedirectPolicy", "update", keeps),
		delete:  ability.NewRecord("RedirectPolicy", "delete", keeps),
	}
}

// The users who read the links list the redirects and check where a reader's
// link leads.
func readsLinks[U User](ctx context.Context, user *U) error {
	if !(*user).CanReadLinks() {
		return auth.Deny(Text.Message(ctx, "redirects.kept_by_editors"))
	}
	return nil
}

// The users who keep the links add, change and remove a redirect, download
// the ones that lead nowhere and open Search Console.
func keepsLinks[U User](ctx context.Context, user *U) error {
	if !(*user).CanKeepLinks() {
		return auth.Deny(Text.Message(ctx, "redirects.kept_by_editors"))
	}
	return nil
}
