package admin

import (
	"context"
	"encoding/json/jsontext"
	"encoding/json/v2"
	"strconv"

	laravel "go.laravel.com"
	"go.laravel.com/model"

	"halogenhq.dev/halogen"

	"demo/models"
)

// Listeners returns the listeners of the newsroom's writes in panel, the
// admin panel: the staff member whom a post names as its reviewer hears of
// it once the post is saved, with a link that opens Publish on it.
func Listeners(panel *halogen.Panel[models.User]) []laravel.Listener {
	var posts *halogen.Resource[models.Post, models.User]
	for _, resource := range panel.Info().Resources {
		if found, ok := resource.(*halogen.Resource[models.Post, models.User]); ok && found.Labels().Slug == "posts" {
			posts = found
		}
	}

	return []laravel.Listener{
		laravel.Listen(func(ctx context.Context, e halogen.RecordCreated) error {
			if change, ok := e.Change("reviewer_id"); ok && e.Resource == "posts" {
				return notifyReviewer(ctx, posts, change.New, e.Key, e.Actor)
			}
			return nil
		}),
		laravel.Listen(func(ctx context.Context, e halogen.RecordUpdated) error {
			if change, ok := e.Change("reviewer_id"); ok && e.Resource == "posts" {
				return notifyReviewer(ctx, posts, change.New, e.Key, e.Actor)
			}
			return nil
		}),
	}
}

// notifyReviewer notifies reviewer of the post whose key is key, unless they
// chose themselves.
func notifyReviewer(ctx context.Context, posts *halogen.Resource[models.Post, models.User], reviewer jsontext.Value, key any, actor string) error {
	var id *int64
	if err := json.Unmarshal(reviewer, &id); err != nil || id == nil || strconv.FormatInt(*id, 10) == actor {
		return nil
	}
	user, err := model.Find[models.User](ctx, *id)
	if err != nil {
		return err
	}
	post, err := model.Find[models.Post](ctx, key)
	if err != nil {
		return err
	}
	review, err := posts.ActionURL[Publish](ctx, &post)
	if err != nil {
		return err
	}
	notification, err := openThePost(ctx, posts, halogen.NewNotification("You review a post"), &post)
	if err != nil {
		return err
	}

	return notification.Actions(halogen.NewNotificationAction("Review now").URL(review).MarkAsRead()).SendToDatabase(ctx, &user)
}
