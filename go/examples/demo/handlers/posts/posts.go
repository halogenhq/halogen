// Package posts holds the website's pages of a post.
package posts

import (
	"encoding/json/v2"
	"html/template"
	"net/http"

	"go.laravel.com/date"
	"go.laravel.com/db"
	"go.laravel.com/model"
	"go.laravel.com/web"

	settings "github.com/halogenhq/halogen-settings/go"

	"demo/admin"
	"demo/models"
	"redirects"
)

type page struct {
	Title       string
	Excerpt     *string
	Author      string
	Publication string
	Content     template.HTML
	// StructuredData is the publisher's JSON-LD, which the template writes
	// into its script element as JSON, with <, > and & escaped, so that no
	// value of the editors' closes the element.
	StructuredData any
}

// Preview shows a post as the website will, before it's published, GET
// /posts/{post}/preview, whose signature shows that the panel gave the link.
func Preview(r *web.Request) *web.Response {
	post, err := model.FromRoute[models.Post](r)
	if err != nil {
		return web.Fail(err)
	}
	author, err := model.Find[models.User](r, post.UserID)
	if err != nil && !db.IsNotFound(err) {
		return web.Fail(err)
	}
	content, err := admin.PostHTML(r, &post)
	if err != nil {
		return web.Fail(err)
	}

	// PostHTML sanitizes the content.
	return web.View("posts.preview", page{Title: post.Title, Excerpt: post.Excerpt, Author: author.Name, Content: template.HTML(content)})
}

// Show shows a public post of a title on the website, GET
// /read/{publication}/{post:slug}, under the title's slug and the post's,
// which the newsletter's stories link to, with the publisher's JSON-LD from
// the publication's settings. A draft, a members' or private post, one
// scheduled for later and one past its last day are missing.
func Show(r *web.Request) *web.Response {
	publication, err := model.FromRoute[models.Publication](r)
	if db.IsNotFound(err) {
		return Missing(r)
	}
	if err != nil {
		return web.Fail(err)
	}
	post, err := model.Query[models.Post]().WhereEq("publication_id", publication.ID).FromRoute(r)
	if db.IsNotFound(err) || (err == nil && !post.IsPublic(date.Now(r))) {
		return Missing(r)
	}
	if err != nil {
		return web.Fail(err)
	}
	author, err := model.Find[models.User](r, post.UserID)
	if err != nil && !db.IsNotFound(err) {
		return web.Fail(err)
	}
	content, err := admin.PostHTML(r, &post)
	if err != nil {
		return web.Fail(err)
	}

	publisher, err := settings.Load[admin.Settings](r)
	if err != nil {
		return web.Fail(err)
	}

	// PostHTML sanitizes the content.
	return web.View("posts.show", page{
		Title: post.Title, Excerpt: post.Excerpt, Author: author.Name, Publication: publication.Name, Content: template.HTML(content),
		StructuredData: structuredData(publisher.StructuredData),
	})
}

// Missing answers an address that the website has no page at: the redirect
// that the Redirects plugin keeps of an old link, or a 404.
func Missing(r *web.Request) *web.Response {
	redirect, err := redirects.Answer(r)
	if err != nil {
		return web.Fail(err)
	}
	if redirect == nil {
		return web.Abort(http.StatusNotFound)
	}

	return redirect
}

// structuredData returns the publisher's JSON-LD as a value, or nil for none.
// Settings refuse JSON that doesn't parse, so none shows when it doesn't.
func structuredData(stored *string) any {
	if stored == nil {
		return nil
	}
	var data any
	if err := json.Unmarshal([]byte(*stored), &data); err != nil {
		return nil
	}

	return data
}
