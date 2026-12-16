// Package posts holds the website's pages of a post.
package posts

import (
	"html/template"
	"net/http"

	"go.laravel.com/date"
	"go.laravel.com/db"
	"go.laravel.com/model"
	"go.laravel.com/web"

	"demo/admin"
	"demo/models"
)

type page struct {
	Title       string
	Excerpt     *string
	Author      string
	Publication string
	Content     template.HTML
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
// which the newsletter's stories link to. A draft, a members' or private
// post, one scheduled for later and one past its last day are not found.
func Show(r *web.Request) *web.Response {
	publication, err := model.FromRoute[models.Publication](r)
	if err != nil {
		return web.Fail(err)
	}
	post, err := model.Query[models.Post]().WhereEq("publication_id", publication.ID).FromRoute(r)
	if err != nil {
		return web.Fail(err)
	}
	if !post.IsPublic(date.Now(r)) {
		return web.Abort(http.StatusNotFound)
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
	return web.View("posts.show", page{Title: post.Title, Excerpt: post.Excerpt, Author: author.Name, Publication: publication.Name, Content: template.HTML(content)})
}
