package redirects

import (
	"context"
	"strconv"
	"strings"
	"time"

	laravel "go.laravel.com"
	"go.laravel.com/auth"
	"go.laravel.com/cache"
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
	// Answer is where the link that the user checked last leads.
	Answer string `json:"answer"`
	// PostLinks is where the website serves a post, as /posts/{slug}.
	PostLinks string `json:"post_links"`
	Kept      int    `json:"kept"`
}

// How long the page keeps the link that a user checked, with its answer
// under it.
const checkedFor = time.Hour

// For the staff who answer a reader whose link no longer works: its form
// takes the link as the reader pasted it, and Check says where it leads,
// under the link, which stays in its field for the next try. Checking
// changes nothing, so the activity log leaves it out.
func checkLinkPage[U User]() *halogen.Page[LinksOverview, U] {
	return halogen.NewPage[LinksOverview](Text.Label("check.title"), ViewAny[U]).
		AccessAbility("RedirectPolicy::view_any").
		Slug("check-link").
		NavigationIcon(schema.IconSearch).
		SubmitLabel(Text.Label("check.submit")).
		WithoutActivityLog().
		Form(func(o *LinksOverview) *form.Form {
			return form.New(
				form.NewTextInput(&o.Link).
					Label(Text.Label("check.link")).
					Required().
					MaxLength(2048).
					HelperText(Text.Label("check.link_help")),
				entries.NewTextEntry(&o.Answer).Label(Text.Label("check.answer")).Placeholder(Text.Label("check.answer_placeholder")),
				entries.NewTextEntry(&o.PostLinks).Label(Text.Label("check.post_links")),
				entries.NewTextEntry(&o.Kept).Label(Text.Label("check.old_links_kept")),
			)
		}).
		MountFunc(func(ctx context.Context, user *U) (*LinksOverview, error) {
			kept, err := model.Query[Redirect]().Count(ctx)
			if err != nil {
				return nil, err
			}
			overview := &LinksOverview{PostLinks: configOf(ctx).PostPath + "{slug}", Kept: kept}
			link, ok, err := cache.Get[string](ctx, checkedKey(*user))
			if err != nil || !ok {
				return overview, err
			}
			overview.Link = link
			overview.Answer, _, err = whereItLeads(ctx, link)

			return overview, err
		}).
		SubmitFunc(func(ctx context.Context, user *U, checked LinksOverview) (*halogen.Notification, error) {
			if err := cache.Put(ctx, checkedKey(*user), checked.Link, checkedFor); err != nil {
				return nil, err
			}
			answer, status, err := whereItLeads(ctx, checked.Link)
			if err != nil {
				return nil, err
			}

			return halogen.NewNotification(answer).Status(status), nil
		})
}

func checkedKey(user auth.Authenticatable) string {
	return "redirects.checked." + user.AuthIdentifier()
}

// whereItLeads says where the path of link leads, or that the website
// serves it as it is, whether the reader pasted it whole, with its query
// string, or only its path.
func whereItLeads(ctx context.Context, link string) (string, schema.Status, error) {
	path := PathOf(link)
	redirect, err := model.Query[Redirect]().WhereEq("from_path", path).First(ctx)
	switch {
	case db.IsNotFound(err):
		return Text.MessageWith(ctx, "check.served", map[string]string{"path": path}), schema.StatusInfo, nil
	case err != nil:
		return "", "", err
	}

	answer := Text.MessageWith(ctx, "check.leads_to", map[string]string{
		"path": path, "to": redirect.ToPath, "code": strconv.Itoa(redirect.Status.Code()),
	})

	return answer, schema.StatusSuccess, nil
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
