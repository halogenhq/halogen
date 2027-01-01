package redirects

import (
	"context"
	"fmt"
	"time"
	"unicode/utf8"

	"go.laravel.com/auth"
	"go.laravel.com/db"
	"go.laravel.com/lang"
	"go.laravel.com/model"

	"halogenhq.dev/halogen/ability"
)

// Status is how long a redirect lasts.
type Status string

// The statuses of a redirect.
const (
	// StatusPermanent is 301: search engines move the old address's ranking
	// to the other one.
	StatusPermanent Status = "permanent"
	// StatusTemporary is 302: the old address comes back, such as a
	// campaign's.
	StatusTemporary Status = "temporary"
)

// In the order that the form offers them.
var statuses = []Status{StatusPermanent, StatusTemporary}

// Code returns the status code that the website answers with.
func (s Status) Code() int {
	if s == StatusTemporary {
		return 302
	}

	return 301
}

// Label returns the status as the panel shows it, in English.
func (s Status) Label() string {
	if s == StatusTemporary {
		return "Temporary (302)"
	}

	return "Permanent (301)"
}

// Redirect is an address of the website that leads to another: one that a
// renamed record left behind, or one that somebody added.
type Redirect struct {
	model.Model

	ID int64 `json:"id"`
	// OwnerType is the morph name of the record whose old address it is, nil
	// for a redirect added by hand.
	OwnerType *string `json:"owner_type"`
	// OwnerID is the key of that record.
	OwnerID *string `json:"owner_id"`
	// FromPath is the old path, such as /blog/rust-in-2026, or a section of
	// the website, such as /blog/*.
	FromPath string `json:"from_path"`
	// ToPath is where it leads: a path, or an address of one of the plugin's
	// ExternalOrigins.
	ToPath string `json:"to_path"`
	Status Status `json:"status" db:",default"`
	// Hits is how many visits it answered.
	Hits      int64      `json:"hits"`
	LastHitAt *time.Time `json:"last_hit_at"`
	CreatedAt time.Time  `json:"created_at"`
	UpdatedAt time.Time  `json:"updated_at"`
}

// TableName returns the redirects' table, apart from a table that the
// application names redirects.
func (Redirect) TableName() string { return "halogen_redirects" }

// Of returns the redirects that record keeps from its renames, oldest first.
func Of[M any](ctx context.Context, record *M) ([]Redirect, error) {
	_, key := ownerOf(*record)

	return OfKey[M](ctx, key)
}

// OfKey returns the redirects that the record of M whose key is key keeps
// from its renames, oldest first.
func OfKey[M any](ctx context.Context, key any) ([]Redirect, error) {
	return model.Query[Redirect]().WhereEq("owner_type", model.MorphName[M]()).WhereEq("owner_id", fmt.Sprint(key)).OrderBy("id").Get(ctx)
}

// Moves the redirects that lead to r on to where it leads, and forgets the
// missing pages that it answers.
func (r *Redirect) settle(ctx context.Context) error {
	if _, isSection := sectionOf(r.FromPath); r.Status == StatusPermanent && !isSection {
		if _, err := model.Query[Redirect]().WhereEq("to_path", r.FromPath).WhereNe("id", r.ID).
			Update(ctx, db.Values{"to_path": r.ToPath}); err != nil {
			return err
		}
	}

	return forgetMissing(ctx, r.FromPath)
}

// MissingPage is an address that visitors asked for and that the website has
// no page at.
type MissingPage struct {
	model.Model

	ID   int64  `json:"id"`
	Path string `json:"path"`
	// Hits is how many visits asked for it, at least.
	Hits int64 `json:"hits"`
	// LinkedFrom is the page that a visitor came from: one of the website's
	// own, or else the first that a browser named.
	LinkedFrom *string `json:"linked_from"`
	// HasOwnLink reports whether a page of the website itself links to it.
	HasOwnLink  bool       `json:"has_own_link"`
	FirstSeenAt time.Time  `json:"first_seen_at"`
	LastSeenAt  time.Time  `json:"last_seen_at"`
	IgnoredAt   *time.Time `json:"ignored_at"`
}

// TableName returns the missing pages' table.
func (MissingPage) TableName() string { return "halogen_missing_pages" }

// Forgets the pages that a redirect from from answers.
func forgetMissing(ctx context.Context, from string) error {
	pages := model.Query[MissingPage]()
	if section, ok := sectionOf(from); ok {
		pages = pages.WhereGroup(func(q *model.Builder[MissingPage]) *model.Builder[MissingPage] {
			return q.WhereEq("path", section).OrWhereRaw("substr(path, 1, ?) = ?", utf8.RuneCountInString(section)+1, section+"/")
		})
	} else {
		pages = pages.WhereEq("path", from)
	}
	_, err := pages.Delete(ctx)

	return err
}

// Who sees the redirects and the missing pages and who changes them, as User
// answers. A plugin declares them once, so that each is one ability wherever
// its panel asks it.
type policies[U User] struct {
	viewAny, create        ability.Ability[U]
	update, delete         ability.Record[U, Redirect]
	viewPages, createPage  ability.Ability[U]
	updatePage, deletePage ability.Record[U, MissingPage]
}

func newPolicies[U User]() policies[U] {
	page := func(ctx context.Context, user *U, _ *MissingPage) error { return manages(ctx, user) }
	redirect := func(ctx context.Context, user *U, _ *Redirect) error { return manages(ctx, user) }

	return policies[U]{
		viewAny:   ability.New("RedirectPolicy", "view_any", sees[U]),
		create:    ability.New("RedirectPolicy", "create", manages[U]),
		update:    ability.NewRecord("RedirectPolicy", "update", redirect),
		delete:    ability.NewRecord("RedirectPolicy", "delete", redirect),
		viewPages: ability.New("MissingPagePolicy", "view_any", sees[U]),
		// Only a visit adds one.
		createPage: ability.New("MissingPagePolicy", "create", func(context.Context, *U) error { return auth.Deny("") }),
		updatePage: ability.NewRecord("MissingPagePolicy", "update", page),
		deletePage: ability.NewRecord("MissingPagePolicy", "delete", page),
	}
}

func sees[U User](ctx context.Context, user *U) error {
	if viewer, ok := any(*user).(interface{ CanViewRedirects() bool }); ok {
		if viewer.CanViewRedirects() {
			return nil
		}
	} else if (*user).CanManageRedirects() {
		return nil
	}

	return auth.Deny(lang.Get(ctx, "You can't see the redirects."))
}

func manages[U User](ctx context.Context, user *U) error {
	if (*user).CanManageRedirects() {
		return nil
	}

	return auth.Deny(lang.Get(ctx, "You can't change the redirects."))
}
