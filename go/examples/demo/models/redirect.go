package models

import "time"

// RedirectStatus is the HTTP status that the website answers an old link
// with.
type RedirectStatus string

// The statuses of a redirect.
const (
	// RedirectStatusMovedPermanently is 301: search engines move the old
	// link's ranking to the new one.
	RedirectStatusMovedPermanently RedirectStatus = "moved_permanently"
	// RedirectStatusPermanentRedirect is 308: as 301, and a form posted to
	// the old link is posted again.
	RedirectStatusPermanentRedirect RedirectStatus = "permanent_redirect"
	// RedirectStatusFound is 302: the old link comes back, such as a
	// campaign's.
	RedirectStatusFound RedirectStatus = "found"
)

// Code returns the status code that the website answers with.
func (s RedirectStatus) Code() int {
	switch s {
	case RedirectStatusPermanentRedirect:
		return 308
	case RedirectStatusFound:
		return 302
	default:
		return 301
	}
}

// Redirect is an old link of the website that leads to another, such as a
// post's before its headline, and with it its slug, changed. The Redirects
// plugin keeps one for each rename, and editors add their own.
type Redirect struct {
	ID int64 `json:"id"`
	// PostID is the post whose old link it is, when a rename made it.
	PostID *int64 `json:"post_id"`
	// FromPath is the old path, such as /posts/rust-in-2026.
	FromPath string `json:"from_path"`
	// ToPath is where it leads, such as /posts/rust-in-2027.
	ToPath    string         `json:"to_path"`
	Status    RedirectStatus `json:"status" db:",default"`
	CreatedAt time.Time      `json:"created_at"`
	UpdatedAt time.Time      `json:"updated_at"`

	Post *Post `json:"post,omitzero" model:"belongs_to"`
}
