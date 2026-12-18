package redirects

import (
	"context"
	"fmt"
	"strings"

	laravel "go.laravel.com"
	"go.laravel.com/db"
	"go.laravel.com/model"

	"halogenhq.dev/halogen"
	"halogenhq.dev/halogen/entries"
	"halogenhq.dev/halogen/form"
	"halogenhq.dev/halogen/schema"
)

// LinksOverview is what the Check a link page shows of the website's links,
// with the link that its form checks.
type LinksOverview struct {
	// Link is the link as the reader sent it.
	Link string `json:"link"`
	// PostLinks is where the website serves a post, as /posts/{slug}.
	PostLinks string `json:"post_links"`
	Kept      int    `json:"kept"`
}

// For the staff who answer a reader whose link no longer works: its form
// takes the link as the reader pasted it, and Check says where it leads.
// Checking changes nothing, so the activity log leaves it out.
func checkLinkPage[U User]() *halogen.Page[LinksOverview, U] {
	return halogen.NewPage[LinksOverview]("Check a link", ViewAny[U]).
		AccessAbility("RedirectPolicy::view_any").
		Slug("check-link").
		NavigationIcon(schema.IconSearch).
		SubmitLabel("Check").
		WithoutActivityLog().
		Form(func(o *LinksOverview) *form.Form {
			return form.New(
				form.NewTextInput(&o.Link).
					Label("Link").
					Required().
					MaxLength(2048).
					HelperText("Paste the link that the reader sent, such as https://theforge.example/posts/a-headline."),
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
		SubmitFunc(func(ctx context.Context, _ *U, checked LinksOverview) (*halogen.Notification, error) {
			return whereItLeads(ctx, checked.Link)
		})
}

// whereItLeads says where the path of link leads, or that the website
// serves it as it is, whether the reader pasted it whole, with its query
// string, or only its path.
func whereItLeads(ctx context.Context, link string) (*halogen.Notification, error) {
	path := PathOf(link)
	redirect, err := model.Query[Redirect]().WhereEq("from_path", path).First(ctx)
	switch {
	case db.IsNotFound(err):
		return halogen.NewNotification(path + " has no redirect: the website serves it as it is.").Status(schema.StatusInfo), nil
	case err != nil:
		return nil, err
	}

	return halogen.NewNotification(fmt.Sprintf("%s leads to %s, with a %d.", path, redirect.ToPath, redirect.Status.Code())).Status(schema.StatusSuccess), nil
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

func configOf(ctx context.Context) *Config {
	return laravel.ServicesOf[*Config](ctx)
}
