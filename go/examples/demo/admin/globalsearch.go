package admin

import (
	"context"

	"go.laravel.com/lang"
	"go.laravel.com/model"

	"halogenhq.dev/halogen"
	"halogenhq.dev/halogen/i18n"

	"demo/models"
)

func searchPosts(_ context.Context, q *model.Builder[models.Post], _ string) (*model.Builder[models.Post], error) {
	return q.With("user", "category"), nil
}

func searchPostDetails(ctx context.Context, post *models.Post) []halogen.GlobalSearchDetail {
	category := lang.Get(ctx, "Uncategorized")
	if post.Category != nil {
		category = post.Category.Name
	}
	return []halogen.GlobalSearchDetail{
		{Label: lang.Get(ctx, "Author"), Value: post.User.Name},
		{Label: lang.Get(ctx, "Category"), Value: category},
	}
}

func searchMeetups(_ context.Context, q *model.Builder[models.Meetup], _ string) (*model.Builder[models.Meetup], error) {
	return q.With("venue"), nil
}

func searchMeetupDetails(ctx context.Context, m *models.Meetup) []halogen.GlobalSearchDetail {
	venue := lang.Get(ctx, "Online")
	if m.Venue != nil {
		venue = m.Venue.Name
	}
	return []halogen.GlobalSearchDetail{
		{Label: lang.Get(ctx, "Venue"), Value: venue},
		{Label: lang.Get(ctx, "Date"), Value: m.StartsAt.In(i18n.Timezone(ctx)).Format("2 Jan 2006, 15:04")},
	}
}

func searchAgendaItemDetails(ctx context.Context, item *models.AgendaItem) []halogen.GlobalSearchDetail {
	return []halogen.GlobalSearchDetail{{Label: lang.Get(ctx, "Meetup"), Value: item.Meetup.Title}}
}
