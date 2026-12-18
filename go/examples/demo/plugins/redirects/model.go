package redirects

import (
	"context"
	"time"

	"go.laravel.com/auth"
	"go.laravel.com/model"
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
// "301 Moved Permanently".
func (s Status) Label() string {
	switch s {
	case StatusPermanentRedirect:
		return "308 Permanent Redirect"
	case StatusFound:
		return "302 Found"
	default:
		return "301 Moved Permanently"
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

const keptByEditors = "The editors keep the website's links."

// RedirectPolicy says who reads and keeps the website's links, by the
// methods of the host's user type U.
type RedirectPolicy[U User] struct{}

// ViewAny lets the users who read the links list the redirects and check
// where a reader's link leads.
func (RedirectPolicy[U]) ViewAny() auth.Ability[U] {
	return func(_ context.Context, user *U) error {
		if !(*user).CanReadLinks() {
			return auth.Deny(keptByEditors)
		}
		return nil
	}
}

// Create lets the users who keep the links add a redirect, download the
// ones that lead nowhere and open Search Console.
func (RedirectPolicy[U]) Create() auth.Ability[U] {
	return func(_ context.Context, user *U) error {
		if !(*user).CanKeepLinks() {
			return auth.Deny(keptByEditors)
		}
		return nil
	}
}

// Update lets the users who keep the links change a redirect.
func (p RedirectPolicy[U]) Update(*Redirect) auth.Ability[U] {
	return p.Create()
}

// Delete lets the users who keep the links remove a redirect.
func (p RedirectPolicy[U]) Delete(*Redirect) auth.Ability[U] {
	return p.Create()
}
