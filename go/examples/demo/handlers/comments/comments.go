// Package comments holds the website's form that readers comment on a post
// with.
package comments

import (
	"net/http"
	"strings"

	"go.laravel.com/date"
	"go.laravel.com/event"
	"go.laravel.com/model"
	"go.laravel.com/validation/rule"
	"go.laravel.com/web"

	"demo/events"
	"demo/models"
)

// newComment is what a reader writes under a post.
type newComment struct {
	AuthorName  string `json:"author_name"`
	AuthorEmail string `json:"author_email"`
	Body        string `json:"body"`
}

// Store saves a reader's comment on a public post that takes comments, POST
// /posts/{post}/comments, for a moderator, with the address that it came
// from, and announces it to the title's moderation queue: any other post is
// a 404.
func Store(r *web.Request) *web.Response {
	post, err := model.FromRoute[models.Post](r, "post")
	if err != nil {
		return web.Fail(err)
	}
	if !post.IsPublic(date.Now(r)) || post.CommentsEnabled == nil || !*post.CommentsEnabled {
		return web.Fail(web.Errorf(http.StatusNotFound, "Not Found"))
	}
	publication, err := model.Find[models.Publication](r, post.PublicationID)
	if err != nil {
		return web.Fail(err)
	}
	var input newComment
	if err := r.ValidateInto(&input,
		rule.Field(&input.AuthorName, rule.Required, rule.Max(255)),
		rule.Field(&input.AuthorEmail, rule.Required, rule.Email, rule.Max(255)),
		rule.Field(&input.Body, rule.Required, rule.Max(10000)),
	); err != nil {
		return web.Fail(err)
	}
	ip := r.IP()
	comment := models.Comment{
		PostID:      post.ID,
		AuthorName:  input.AuthorName,
		AuthorEmail: strings.ToLower(input.AuthorEmail),
		Body:        input.Body,
		IPAddress:   &ip,
	}
	if err := model.Create(r, &comment); err != nil {
		return web.Fail(err)
	}
	if err := event.Dispatch(r, events.CommentPosted{Publication: publication.Slug, Comment: comment.ID}); err != nil {
		return web.Fail(err)
	}

	return web.JSON(map[string]any{"status": comment.Status}).WithStatus(http.StatusCreated)
}
