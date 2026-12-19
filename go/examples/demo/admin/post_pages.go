package admin

import (
	"context"
	"time"

	"go.laravel.com/model"

	"halogenhq.dev/halogen"
	"halogenhq.dev/halogen/form"
	"halogenhq.dev/halogen/schema"

	"demo/admin/newsroom"
	"demo/models"
)

// SearchListing is the listing a reader sees in search results.
type SearchListing struct {
	Title        string  `json:"title"`
	Slug         string  `json:"slug"`
	Description  *string `json:"description"`
	CanonicalURL *string `json:"canonical_url" db:"canonical_url"`
}

func postPages() *halogen.SubNavigation[models.Post, models.User] {
	preview := panels.NewRecordPage[SearchListing, models.Post](newsroom.Words.Label("posts.seo_preview")).NavigationIcon(schema.IconSearch).
		Form(func(s *SearchListing) *form.Form {
			return form.New(
				form.NewTextInput(&s.Title).Label(newsroom.Words.Label("posts.title")).MaxLength(60),
				form.NewTextInput(&s.Slug).Label(newsroom.Words.Label("posts.slug")).Prefix("/"),
				form.NewTextarea(&s.Description).Label(newsroom.Words.Label("posts.seo_description")).MaxLength(160).Autosize(),
				form.NewTextInput(&s.CanonicalURL).Label(newsroom.Words.Label("posts.canonical_url")).URL(),
			)
		}).
		MountFunc(func(_ context.Context, _ *models.User, p *models.Post) (*SearchListing, error) {
			title := p.Title
			if p.SEOTitle != nil {
				title = *p.SEOTitle
			}
			return &SearchListing{title, p.Slug, p.Excerpt, p.CanonicalURL}, nil
		})
	return panels.NewSubNavigation[models.Post]().View().Edit().Relation(PostComments()).Relation(PostTags()).Page(preview)
}

func postHeading(key newsroom.Key) func(context.Context, halogen.RecordLessPage, *models.User) (schema.PageHeading, error) {
	return func(ctx context.Context, page halogen.RecordLessPage, _ *models.User) (schema.PageHeading, error) {
		if page == halogen.RecordLessPageIndex {
			return schema.PageHeading{Subheading: new(newsroom.Words.Message(ctx, key))}, nil
		}
		return schema.PageHeading{}, nil
	}
}

// No tab of the whole shelf matches a post published 90 days ago, and the
// partners' feed and spreadsheet add new posts, so the archive's list has
// neither.
func archivedPosts(posts *Resource[models.Post]) *Resource[models.Post] {
	label := newsroom.Words.Label("posts.archived")
	return posts.Clone().Slug("archived-posts").PluralModelLabel(label).NavigationLabel(label).NavigationIcon(schema.IconArchive).WithoutCreatePage().PageHeadingFunc(postHeading("posts.archived_subheading")).
		Table(postsTable).IndexHeaderActions().
		QueryFunc(func(_ context.Context, q *model.Builder[models.Post], u *models.User) *model.Builder[models.Post] {
			if u.Role.IsWriter() {
				q = q.WhereEq("user_id", u.ID)
			}
			return q.WhereEq("published", true).Where("published_at", "<", time.Now().AddDate(0, 0, -90))
		})
}
