package action

import (
	"context"
	"fmt"

	"go.laravel.com/auth"

	"halogenhq.dev/halogen/i18n"
	"halogenhq.dev/halogen/internal/bind"
	"halogenhq.dev/halogen/internal/messages"
	"halogenhq.dev/halogen/internal/names"
	"halogenhq.dev/halogen/internal/optional"
	"halogenhq.dev/halogen/internal/rows"
	"halogenhq.dev/halogen/internal/users"
	"halogenhq.dev/halogen/schema"
)

// URLAction is an action that opens a URL of each record, such as the
// post on the website, and runs nothing on the server. Its ID comes from its
// label by the naming rule. A record whose URL is empty, or whose scheme is
// none of http, https, mailto and tel, doesn't show it.
type URLAction[M any] struct {
	actionBinding
	trigger[*URLAction[M]]

	url       func(ctx context.Context, record *M) (string, error)
	visible   func(record *M) bool
	allows    *users.Named
	users     users.Taken
	newTab    bool
	labelText string
}

// NewURLAction returns an action labelled label, that opens a URL of a record of M, which URLFunc gives:
//
//	action.NewURLAction[models.Post]("Open original").URLFunc(func(_ context.Context, p *models.Post) (string, error) {
//		return p.CanonicalURL, nil
//	})
func NewURLAction[M any, L i18n.Words](label L) *URLAction[M] {
	a := &URLAction[M]{}
	a.labelText, a.labelKey = messages.WordsOf(label)
	a.self, a.actionBinding = a, bind.PlacedAction(a.bindAction)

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
func (a *URLAction[M]) VisibleFor[U any, A ~func() auth.Ability[U]](ability A) *URLAction[M] {
	a.users.Add[U]()
	a.allows = users.NamedOf(ability)

	return a
}

// OpenURLInNewTab opens the URL in a new tab.
func (a *URLAction[M]) OpenURLInNewTab() *URLAction[M] {
	a.newTab = true

	return a
}

func (a *URLAction[M]) bindAction(target bind.ActionTarget) (bind.ActionItem, error) {
	name := names.Kebab(a.labelText)
	if err := checkTarget[M, any](bind.ActionTarget{Model: target.Model}, name); err != nil {
		return bind.ActionItem{}, err
	}
	if a.url == nil {
		return bind.ActionItem{}, fmt.Errorf("the %s action has no URL: set it with URLFunc", name)
	}
	if target.User != nil {
		if err := a.users.Check(target.User); err != nil {
			return bind.ActionItem{}, fmt.Errorf("the %s action %w", name, err)
		}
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
	if err := a.allows.Problem("the " + name + " action's VisibleFor"); err != nil {
		return bind.ActionItem{}, err
	}
	if a.allows != nil {
		action.Check, action.Authorize = a.allows, func(ctx context.Context, _ any) error { return a.allows.Check(ctx) }
	}
	a.apply(&action.Schema, a.labelText)
	a.bindLabel(action)

	return bind.ActionItem{Action: action}, nil
}

// ResourceURLAction is an action in the header of a resource's list or
// create page that opens a URL for the request's user, such as the list's
// tab of the records that wait for them, and runs nothing on the server. Its
// ID comes from its label by the naming rule. A URL that is empty, or whose
// scheme is none of http, https, mailto and tel, hides it. The panel fails
// to boot when one of its functions takes another user type than the
// panel's.
type ResourceURLAction struct {
	actionBinding
	userURL[*ResourceURLAction]
}

// NewResourceURLAction returns an action labelled label, that opens the URL that URLFunc gives for the user, which a
// resource lists in its IndexHeaderActions or CreateHeaderActions:
//
//	action.NewResourceURLAction("Pending").Badge().
//		URLFunc(func(ctx context.Context, _ *models.User) (string, error) {
//			return widgets.NewListURL(comments).
//				Filter(func(c *models.Comment) *models.CommentStatus { return &c.Status }, models.CommentStatusPending).
//				URL(ctx)
//		})
func NewResourceURLAction[L i18n.Words](label L) *ResourceURLAction {
	a := &ResourceURLAction{}
	a.labelText, a.labelKey = messages.WordsOf(label)
	a.self, a.actionBinding = a, bind.PlacedAction(a.bindAction)

	return a
}

func (a *ResourceURLAction) bindAction(target bind.ActionTarget) (bind.ActionItem, error) {
	bound, err := a.bindURL(target)
	if err != nil {
		return bind.ActionItem{}, err
	}
	bound.Schema.ResourceAction = new(true)

	return bind.ActionItem{Action: bound}, nil
}

// PageURLAction is an action in the header of a page or a dashboard that
// opens a URL for the request's user, such as the documentation of what a
// settings page sets, and runs nothing on the server. It hides and takes its
// ID as a [ResourceURLAction] does.
type PageURLAction struct {
	actionBinding
	userURL[*PageURLAction]
}

// NewPageURLAction returns an action labelled label, that opens the URL that URLFunc gives for the user, which a page, a
// custom page or a dashboard lists in its HeaderActions:
//
//	action.NewPageURLAction("API documentation").OpenURLInNewTab().
//		URLFunc(func(context.Context, *models.User) (string, error) {
//			return "https://example.com/docs/api", nil
//		})
func NewPageURLAction[L i18n.Words](label L) *PageURLAction {
	a := &PageURLAction{}
	a.labelText, a.labelKey = messages.WordsOf(label)
	a.self, a.actionBinding = a, bind.PlacedAction(a.bindAction)

	return a
}

func (a *PageURLAction) bindAction(target bind.ActionTarget) (bind.ActionItem, error) {
	bound, err := a.bindURL(target)
	if err != nil {
		return bind.ActionItem{}, err
	}
	bound.OnPage = true

	return bind.ActionItem{Action: bound}, nil
}

// A userURL opens a URL for the request's user on no record. S is the action that embeds it, which its methods return.
type userURL[S any] struct {
	trigger[S]

	url        func(ctx context.Context) (string, error)
	allows     *users.Named
	countBadge func(ctx context.Context) (*schema.NavigationBadge, error)
	users      users.Taken
	newTab     bool
	labelText  string
}

// URLFunc sets the URL that the action opens for user, for the request on
// ctx, which builds a URL of the panel and the tenant. An error fails the
// page.
func (a *userURL[S]) URLFunc[U any](url func(ctx context.Context, user *U) (string, error)) S {
	a.users.Add[U]()
	a.url = users.ReadOf(url)

	return a.self
}

// VisibleFor shows the action only to the users whom ability allows, a
// policy's function without a record.
func (a *userURL[S]) VisibleFor[U any, A ~func() auth.Ability[U]](ability A) S {
	a.users.Add[U]()
	a.allows = users.NamedOf(ability)

	return a.self
}

// CountBadgeFunc sets the badge on the trigger's corner to the one that
// badge reads for the page's user, or none for nil, in place of CountBadge,
// such as how many records wait for them. The page reads it after it shows.
func (a *userURL[S]) CountBadgeFunc[U any](badge func(ctx context.Context, user *U) (*schema.NavigationBadge, error)) S {
	a.users.Add[U]()
	a.countBadge = users.ReadOf(badge)

	return a.self
}

// OpenURLInNewTab opens the URL in a new tab.
func (a *userURL[S]) OpenURLInNewTab() S {
	a.newTab = true

	return a.self
}

func (a *userURL[S]) bindURL(target bind.ActionTarget) (*bind.Action, error) {
	name := names.Kebab(a.labelText)
	if err := a.users.Check(target.User); err != nil {
		return nil, fmt.Errorf("the %s action %w", name, err)
	}
	if a.url == nil {
		return nil, fmt.Errorf("the %s action has no URL: set it with URLFunc", name)
	}
	url := a.url
	action := &bind.Action{
		Kind:   bind.ActionURL,
		Schema: schema.Action{Name: name, OpenURLInNewTab: optional.Of(a.newTab)},
		URL:    func(ctx context.Context, _ any) (string, error) { return url(ctx) },
	}
	if err := a.allows.Problem("the " + name + " action's VisibleFor"); err != nil {
		return nil, err
	}
	if a.allows != nil {
		action.Check, action.Authorize = a.allows, func(ctx context.Context, _ any) error { return a.allows.Check(ctx) }
	}
	if a.countBadge != nil {
		action.Schema.CountBadge = new(true)
		action.CountBadge = a.countBadge
	}
	a.apply(&action.Schema, a.labelText)
	a.bindLabel(action)

	return action, nil
}
