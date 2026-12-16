package action

import (
	"context"
	"fmt"
	"reflect"

	"go.laravel.com/auth"

	"halogenhq.dev/halogen/internal/bind"
	"halogenhq.dev/halogen/internal/names"
	"halogenhq.dev/halogen/internal/optional"
	"halogenhq.dev/halogen/internal/rows"
	"halogenhq.dev/halogen/schema"
)

// URLAction is an action that opens a URL of each record, such as the
// post on the website, and runs nothing on the server. Its ID comes from its
// label by the naming rule. A record whose URL is empty, or whose scheme is
// none of http, https, mailto and tel, doesn't show it.
type URLAction[M any] struct {
	trigger[*URLAction[M]]

	url       func(ctx context.Context, record *M) (string, error)
	visible   func(record *M) bool
	allows    func(ctx context.Context) error
	allowsFor reflect.Type
	newTab    bool
	labelText string
}

// NewURLAction returns an action labelled label that opens a URL of a
// record of M, which URLFunc gives:
//
//	action.NewURLAction[models.Post]("Open original").URLFunc(func(_ context.Context, p *models.Post) (string, error) {
//		return p.CanonicalURL, nil
//	})
func NewURLAction[M any](label string) *URLAction[M] {
	a := &URLAction[M]{labelText: label}
	a.self = a

	return a
}

// URLFunc sets the URL that the action opens on a record, for the request
// on ctx, which builds a URL of the panel and the tenant, such as another
// resource's create page with the record filled in:
//
//	URLFunc(func(ctx context.Context, post *models.Post) (string, error) {
//		return comments.CreateURL(ctx, func(data *form.FormData[models.Comment]) {
//			data.Set(&data.Record().PostID, post.ID)
//		})
//	})
//
// A record whose URL is empty, or isn't relative nor over the web, mail
// or the phone, hides the action. An error fails the page.
func (a *URLAction[M]) URLFunc(url func(ctx context.Context, record *M) (string, error)) *URLAction[M] {
	a.url = url

	return a
}

// VisibleFunc shows the action on the records for which visible holds.
func (a *URLAction[M]) VisibleFunc(visible func(record *M) bool) *URLAction[M] {
	a.visible = visible

	return a
}

// VisibleFor shows the action only to the users whom ability allows, a
// policy's function without a record, such as the users who may add what
// its page creates.
func (a *URLAction[M]) VisibleFor[U any](ability func() auth.Ability[U]) *URLAction[M] {
	a.allows, a.allowsFor = func(ctx context.Context) error { return auth.Authorize(ctx, ability()) }, reflect.TypeFor[U]()

	return a
}

// OpenURLInNewTab opens the URL in a new tab.
func (a *URLAction[M]) OpenURLInNewTab() *URLAction[M] {
	a.newTab = true

	return a
}

// BindAction binds the action over its resource.
func (a *URLAction[M]) BindAction(target bind.ActionTarget) (bind.ActionItem, error) {
	name := names.Kebab(a.labelText)
	if err := checkTarget[M, any](bind.ActionTarget{Model: target.Model}, name); err != nil {
		return bind.ActionItem{}, err
	}
	if a.url == nil {
		return bind.ActionItem{}, fmt.Errorf("the %s action has no URL: set it with URLFunc", name)
	}
	if a.allowsFor != nil && target.User != nil && a.allowsFor != target.User {
		return bind.ActionItem{}, fmt.Errorf("the %s action's VisibleFor allows a *%s, but the panel's users are %s: write the ability over *%s", name, a.allowsFor.Name(), target.User.Name(), target.User.Name())
	}
	action := &bind.Action{
		Kind:   bind.ActionURL,
		Schema: schema.Action{Name: name, OpenURLInNewTab: optional.Of(a.newTab)},
		URL: func(ctx context.Context, record any) (string, error) {
			return a.url(ctx, rows.As[M](record))
		},
	}
	if a.visible != nil {
		action.Visible = func(_ context.Context, record any) bool { return a.visible(rows.As[M](record)) }
	}
	if a.allows != nil {
		allows := a.allows
		action.Authorize = func(ctx context.Context, _ any) error { return allows(ctx) }
	}
	a.apply(&action.Schema, a.labelText)

	return bind.ActionItem{Action: action}, nil
}

// ResourceURLAction is an action in the header of a resource's list or
// create page that opens a URL for the request's user, of the user type U,
// such as the list's tab of the records that wait for them, and runs
// nothing on the server. Its ID comes from its label by the naming rule. A
// URL that is empty, or whose scheme is none of http, https, mailto and tel,
// hides it.
type ResourceURLAction[U any] struct {
	trigger[*ResourceURLAction[U]]

	url        func(ctx context.Context, user *U) (string, error)
	allows     func(ctx context.Context) error
	countBadge func(ctx context.Context, user *U) (*schema.NavigationBadge, error)
	newTab     bool
	labelText  string
}

// NewResourceURLAction returns an action labelled label that opens the URL
// that URLFunc gives for the user, which a resource lists in its
// IndexHeaderActions or CreateHeaderActions:
//
//	action.NewResourceURLAction[models.User]("Pending").Badge().
//		URLFunc(func(ctx context.Context, _ *models.User) (string, error) {
//			return widgets.NewListURL(comments).
//				Filter(func(c *models.Comment) *models.CommentStatus { return &c.Status }, models.CommentStatusPending).
//				URL(ctx)
//		})
func NewResourceURLAction[U any](label string) *ResourceURLAction[U] {
	a := &ResourceURLAction[U]{labelText: label}
	a.self = a

	return a
}

// URLFunc sets the URL that the action opens for user, for the request on
// ctx, which builds a URL of the panel and the tenant. An error fails the
// page.
func (a *ResourceURLAction[U]) URLFunc(url func(ctx context.Context, user *U) (string, error)) *ResourceURLAction[U] {
	a.url = url

	return a
}

// VisibleFor shows the action only to the users whom ability allows, a
// policy's function without a record.
func (a *ResourceURLAction[U]) VisibleFor(ability func() auth.Ability[U]) *ResourceURLAction[U] {
	a.allows = func(ctx context.Context) error { return auth.Authorize(ctx, ability()) }

	return a
}

// CountBadgeFunc sets the badge on the trigger's corner to the one that
// badge reads for the page's user, or none for nil, in place of CountBadge,
// such as how many records wait for them. The page reads it after it shows.
func (a *ResourceURLAction[U]) CountBadgeFunc(badge func(ctx context.Context, user *U) (*schema.NavigationBadge, error)) *ResourceURLAction[U] {
	a.countBadge = badge

	return a
}

// OpenURLInNewTab opens the URL in a new tab.
func (a *ResourceURLAction[U]) OpenURLInNewTab() *ResourceURLAction[U] {
	a.newTab = true

	return a
}

// BindAction binds the action over its resource, whose users are U.
func (a *ResourceURLAction[U]) BindAction(target bind.ActionTarget) (bind.ActionItem, error) {
	name := names.Kebab(a.labelText)
	if err := checkTarget[struct{}, U](bind.ActionTarget{User: target.User}, name); err != nil {
		return bind.ActionItem{}, err
	}
	if a.url == nil {
		return bind.ActionItem{}, fmt.Errorf("the %s action has no URL: set it with URLFunc", name)
	}
	url := a.url
	action := &bind.Action{
		Kind:   bind.ActionURL,
		Schema: schema.Action{Name: name, OpenURLInNewTab: optional.Of(a.newTab), ResourceAction: new(true)},
		URL: func(ctx context.Context, _ any) (string, error) {
			return url(ctx, auth.User[U](ctx))
		},
	}
	if a.allows != nil {
		allows := a.allows
		action.Authorize = func(ctx context.Context, _ any) error { return allows(ctx) }
	}
	if badge := a.countBadge; badge != nil {
		action.Schema.CountBadge = new(true)
		action.CountBadge = func(ctx context.Context) (*schema.NavigationBadge, error) { return badge(ctx, auth.User[U](ctx)) }
	}
	a.apply(&action.Schema, a.labelText)

	return bind.ActionItem{Action: action}, nil
}
