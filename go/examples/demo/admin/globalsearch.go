package admin

import (
	"context"

	"go.laravel.com/model"

	"halogenhq.dev/halogen"
	"halogenhq.dev/halogen/i18n"

	"demo/models"
)

func searchPosts(q *model.Builder[models.Post], _ string) *model.Builder[models.Post] {
	return q.With("user", "category")
}

func searchPostDetails(ctx context.Context, post *models.Post) []halogen.GlobalSearchDetail {
	category := newsroomCatalog.Message(ctx, "search.uncategorized")
	if post.Category != nil {
		category = post.Category.Name
	}
	return []halogen.GlobalSearchDetail{
		{Label: newsroomCatalog.Message(ctx, "search.author"), Value: post.User.Name},
		{Label: newsroomCatalog.Message(ctx, "search.category"), Value: category},
	}
}

func searchMeetups(q *model.Builder[models.Meetup], _ string) *model.Builder[models.Meetup] {
	return q.With("venue")
}

func searchMeetupDetails(ctx context.Context, m *models.Meetup) []halogen.GlobalSearchDetail {
	venue := newsroomCatalog.Message(ctx, "search.online")
	if m.Venue != nil {
		venue = m.Venue.Name
	}
	return []halogen.GlobalSearchDetail{
		{Label: newsroomCatalog.Message(ctx, "search.venue"), Value: venue},
		{Label: newsroomCatalog.Message(ctx, "search.date"), Value: m.StartsAt.In(i18n.Timezone(ctx)).Format("2 Jan 2006, 15:04")},
	}
}

func searchAgendaItemDetails(ctx context.Context, item *models.AgendaItem) []halogen.GlobalSearchDetail {
	return []halogen.GlobalSearchDetail{{Label: newsroomCatalog.Message(ctx, "search.meetup"), Value: item.Meetup.Title}}
}
