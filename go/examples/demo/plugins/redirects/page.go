package redirects

import (
	"context"
	"fmt"
	"strings"

	laravel "go.laravel.com"
	"go.laravel.com/db"
	"go.laravel.com/model"

	"halogenhq.dev/halogen"
	"halogenhq.dev/halogen/action"
	"halogenhq.dev/halogen/entries"
	"halogenhq.dev/halogen/form"
)

// LinksOverview is what the Check a link page shows of the website's links.
type LinksOverview struct {
	// PostLinks is where the website serves a post, as /posts/{slug}.
	PostLinks string `json:"post_links"`
	Kept      int    `json:"kept"`
}

// checkLinkPage is where a link leads, for the staff who answer a reader
// whose link no longer works: the header's Check a link takes the link as
// the reader pasted it.
func checkLinkPage[U User]() *halogen.Page[LinksOverview, U] {
	return halogen.NewPage[LinksOverview, U]("Check a link", ViewAny[U]).
		AccessAbility("RedirectPolicy::view_any").
		Slug("check-link").
		NavigationIcon("search").
		Form(func(o *LinksOverview) *form.Form {
			return form.New(
				entries.NewTextEntry(&o.PostLinks).Label("Post links"),
				entries.NewTextEntry(&o.Kept).Label("Old links kept"),
			)
		}).
		MountFunc(func(ctx context.Context, _ *U) (*LinksOverview, error) {
			kept, err := model.Query[Redirect]().Count(ctx)
			if err != nil {
				return nil, err
			}

			return &LinksOverview{PostLinks: configOf(ctx).PostPath + "{slug}", Kept: kept}, nil
		}).
		HeaderActions(action.NewPageAction(CheckLink[U]{}))
}

// CheckLinkInput is the link that CheckLink checks.
type CheckLinkInput struct {
	Link string `json:"link"`
}

// CheckLink tells where a link of the website leads, whether the reader
// pasted it whole, with its query string, or only its path.
type CheckLink[U User] struct{}

// Definition asks for the link as the reader sent it.
func (CheckLink[U]) Definition(d *action.Definition[struct{}, CheckLinkInput]) *action.Definition[struct{}, CheckLinkInput] {
	// A generic type's name carries its type arguments, so the action names
	// itself as the Rust crate's does.
	return d.Name("check-link").
		Label("Check a link").
		Icon("search").
		ModalDescription("Paste the link that the reader sent, such as https://theforge.example/posts/a-headline.").
		ModalSubmitActionLabel("Check").
		Schema(func(i *CheckLinkInput) []form.Component {
			return []form.Component{form.NewTextInput(&i.Link).Label("Link").Required().MaxLength(2048)}
		})
}

// Authorize lets the users who read the links check one.
func (CheckLink[U]) Authorize(ctx context.Context, user *U) error {
	return ViewAny[U]()(ctx, user)
}

// Handle says where the link's path leads, or that the website serves it
// as it is.
func (CheckLink[U]) Handle(ctx context.Context, _ *U, input CheckLinkInput) (*action.Result, error) {
	path := PathOf(input.Link)
	redirect, err := model.Query[Redirect]().WhereEq("from_path", path).First(ctx)
	switch {
	case db.IsNotFound(err):
		return action.Notify(halogen.NewNotification(path + " has no redirect: the website serves it as it is.").Status(halogen.StatusInfo)), nil
	case err != nil:
		return nil, err
	}

	return action.Notify(halogen.NewNotification(fmt.Sprintf("%s leads to %s, with a %d.", path, redirect.ToPath, redirect.Status.Code())).Status(halogen.StatusSuccess)), nil
}

// PathOf returns the path of link, without its scheme and host, its query
// string and fragment, or a trailing slash:
// https://theforge.example/posts/a/?utm_source=x is /posts/a.
func PathOf(link string) string {
	link = strings.TrimSpace(link)
	path := link
	if _, rest, ok := strings.Cut(link, "://"); ok {
		path = "/"
		if slash := strings.IndexByte(rest, '/'); slash >= 0 {
			path = rest[slash:]
		}
	}
	if end := strings.IndexAny(path, "?#"); end >= 0 {
		path = path[:end]
	}
	path = strings.TrimRight(path, "/")
	if !strings.HasPrefix(path, "/") {
		path = "/" + path
	}

	return path
}

// configOf returns the plugin's settings that the application installed.
func configOf(ctx context.Context) *Config {
	return laravel.ServicesOf[*Config](ctx)
}
