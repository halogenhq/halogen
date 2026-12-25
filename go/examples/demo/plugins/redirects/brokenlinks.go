package redirects

import (
	"context"
	"encoding/csv"
	"io"
	"strings"

	"go.laravel.com/auth"
	"go.laravel.com/lang"
	"go.laravel.com/model"
	"go.laravel.com/urls"
	"go.laravel.com/web"
)

// BrokenLinksNoticeProps is what BrokenLinksNotice, the editors' notice at
// the end of the sidebar's navigation, receives as props, which
// resources/js/halogen/broken-links-notice.schema.json describes.
type BrokenLinksNoticeProps struct {
	// Count is how many redirects lead to a post that no longer exists.
	Count int `json:"count"`
	// URL is where their list downloads, as a CSV file.
	URL string `json:"url"`
	// Lead says how many lead nowhere, in the user's language.
	Lead string `json:"lead"`
	// Download is the label of the link to their list, in the user's
	// language.
	Download string `json:"download"`
}

// BrokenLinks returns the redirects that lead to a post's link that none of
// the posts that links serves has, oldest first, such as an editor's
// redirect that outlived the post it named. A reader who follows one lands
// on a 404.
func BrokenLinks(ctx context.Context, links PostLinks) ([]Redirect, error) {
	postPath := configOf(ctx).PostPath
	// LIKE's _ matches any character, so the prefix is checked again below.
	redirects, err := model.Query[Redirect]().WhereLike("to_path", postPath+"%", true).OrderBy("id").Get(ctx)
	if err != nil {
		return nil, err
	}
	endings, err := links.LinkEndings(ctx)
	if err != nil {
		return nil, err
	}
	served := make(map[string]bool, len(endings))
	for _, ending := range endings {
		served[ending] = true
	}
	var broken []Redirect
	for _, redirect := range redirects {
		if ending, ok := strings.CutPrefix(redirect.ToPath, postPath); ok && !served[ending] {
			broken = append(broken, redirect)
		}
	}

	return broken, nil
}

const brokenLinksRoute = "redirects.broken-links"

// Each visit of an editor computes it.
func (p *Plugin[U]) brokenLinksNotice(ctx context.Context) (BrokenLinksNoticeProps, error) {
	broken, err := BrokenLinks(ctx, p.links)
	if err != nil {
		return BrokenLinksNoticeProps{}, err
	}
	url, err := urls.Route(ctx, "halogen."+p.panel+"."+brokenLinksRoute)

	return BrokenLinksNoticeProps{
		Count:    len(broken),
		URL:      url,
		Lead:     lang.Choice(ctx, len(broken), ":count redirect leads nowhere", ":count redirects lead nowhere"),
		Download: lang.Get(ctx, "Download the list"),
	}, err
}

// GET {panel}/redirects/broken-links.
func (p *Plugin[U]) downloadBrokenLinks(r *web.Request) *web.Response {
	if err := auth.Authorize(r, p.policy.create()); err != nil {
		return web.Fail(err)
	}
	broken, err := BrokenLinks(r, p.links)
	if err != nil {
		return web.Fail(err)
	}

	return web.StreamDownload("broken-links.csv", func(w io.Writer) error {
		rows := csv.NewWriter(w)
		if err := rows.Write([]string{"from_path", "to_path"}); err != nil {
			return err
		}
		for _, redirect := range broken {
			if err := rows.Write([]string{redirect.FromPath, redirect.ToPath}); err != nil {
				return err
			}
		}
		rows.Flush()

		return rows.Error()
	}).WithHeader("Content-Type", "text/csv; charset=utf-8")
}
