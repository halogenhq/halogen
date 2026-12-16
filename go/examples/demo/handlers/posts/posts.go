// Package posts holds the website's page of a post.
package posts

import (
	"html/template"

	"go.laravel.com/db"
	"go.laravel.com/model"
	"go.laravel.com/web"

	"demo/admin"
	"demo/models"
)

type page struct {
	Title   string
	Excerpt *string
	Author  string
	Content template.HTML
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
