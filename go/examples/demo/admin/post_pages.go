package admin

import (
	"context"
	"time"

	"go.laravel.com/model"

	"halogenhq.dev/halogen"
	"halogenhq.dev/halogen/form"
	"halogenhq.dev/halogen/schema"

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
	preview := halogen.NewRecordPage[SearchListing, models.Post, models.User]("SEO preview").NavigationIcon(schema.IconSearch).
		Form(func(s *SearchListing) *form.Form {
			return form.New(
				form.NewTextInput(&s.Title).MaxLength(60),
				form.NewTextInput(&s.Slug).Prefix("/"),
				form.NewTextarea(&s.Description).MaxLength(160).Autosize(),
				form.NewTextInput(&s.CanonicalURL).Label("Canonical URL").URL(),
			)
		}).
		MountFunc(func(_ context.Context, _ *models.User, p *models.Post) (*SearchListing, error) {
			title := p.Title
			if p.SEOTitle != nil {
				title = *p.SEOTitle
			}
			return &SearchListing{title, p.Slug, p.Excerpt, p.CanonicalURL}, nil
		})
	return halogen.NewSubNavigation[models.Post, models.User]().View().Edit().Relation(PostComments()).Relation(PostTags()).Page(preview)
}

func postHeading(key newsroomKey) func(context.Context, halogen.RecordLessPage, *models.User) (schema.PageHeading, error) {
	return func(ctx context.Context, page halogen.RecordLessPage, _ *models.User) (schema.PageHeading, error) {
		if page == halogen.RecordLessPageIndex {
			return schema.PageHeading{Subheading: new(newsroomCatalog.Message(ctx, key))}, nil
		}
		return schema.PageHeading{}, nil
	}
}

func archivedPosts(posts *halogen.Resource[models.Post, models.User]) *halogen.Resource[models.Post, models.User] {
	return posts.Clone().Slug("archived-posts").PluralModelLabel("archived posts").NavigationLabel("Archived posts").NavigationIcon(schema.IconArchive).WithoutCreatePage().PageHeadingFunc(postHeading("posts.archived_subheading")).
		QueryFunc(func(q *model.Builder[models.Post], u *models.User) *model.Builder[models.Post] {
			if u.Role.IsWriter() {
				q = q.WhereEq("user_id", u.ID)
			}
			return q.WhereEq("published", true).Where("published_at", "<", time.Now().AddDate(0, 0, -90))
		})
}
