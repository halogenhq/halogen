package events

import (
	"context"
	"fmt"
	"time"

	"go.laravel.com/model"
	"go.laravel.com/urls"

	"demo/models"
)

// PostPublished is a post that every reader may see and that came out, or
// has its date, which the title's syndication partners hear of.
type PostPublished struct{ Post models.Post }

// WebhookName names the event to the partners.
func (PostPublished) WebhookName() string { return "post.published" }

// WebhookLabel names the event in the panel.
func (PostPublished) WebhookLabel() string { return "A post is published" }

// WebhookTenant is the post's title.
func (e PostPublished) WebhookTenant() string { return titleOf(e.Post) }

// WebhookPayload is the post as the website lists it.
func (e PostPublished) WebhookPayload(ctx context.Context) (any, error) { return summary(ctx, e.Post) }

// PostWithdrawn is a post that the partners heard of and that left the
// website.
type PostWithdrawn struct{ Post models.Post }

// WebhookName names the event to the partners.
func (PostWithdrawn) WebhookName() string { return "post.withdrawn" }

// WebhookLabel names the event in the panel.
func (PostWithdrawn) WebhookLabel() string { return "A post is withdrawn" }

// WebhookTenant is the post's title.
func (e PostWithdrawn) WebhookTenant() string { return titleOf(e.Post) }

// WebhookPayload is the post as the website listed it.
func (e PostWithdrawn) WebhookPayload(ctx context.Context) (any, error) { return summary(ctx, e.Post) }

func titleOf(post models.Post) string { return fmt.Sprintf("Publication:%d", post.PublicationID) }

type postSummary struct {
	ID          int64      `json:"id"`
	Title       string     `json:"title"`
	URL         string     `json:"url"`
	PublishedAt *time.Time `json:"published_at"`
}

func summary(ctx context.Context, post models.Post) (any, error) {
	title, err := model.Find[models.Publication](ctx, post.PublicationID)
	if err != nil {
		return nil, err
	}
	url, err := urls.Route(ctx, "posts.show", "publication", title.Slug, "post", post.Slug)
	if err != nil {
		return nil, err
	}

	return postSummary{ID: post.ID, Title: post.Title, URL: url, PublishedAt: post.PublishedAt}, nil
}
