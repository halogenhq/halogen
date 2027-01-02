package admin

import (
	"context"
	"time"

	"go.laravel.com/lang"
	"go.laravel.com/model"

	"halogenhq.dev/halogen"
	"halogenhq.dev/halogen/action"
	"halogenhq.dev/halogen/form"
	"halogenhq.dev/halogen/i18n"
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

func postPages(comments *Resource[models.Comment]) *halogen.SubNavigation[models.Post, models.User] {
	preview := panels.NewRecordPage[SearchListing, models.Post]("SEO preview").NavigationIcon(schema.IconSearch).
		Form(func(s *SearchListing) *form.Form {
			return form.New(
				form.NewText("Engines cut a title after about 60 characters and a description after about 160"),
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
		}).
		HeaderActions(action.NewEditAction(), action.NewRecordAction(SharePreview{}))
	return panels.NewSubNavigation[models.Post]().View().Edit().Relation(PostComments(comments)).Relation(PostTags()).Page(preview)
}

func postHeading(text string) func(context.Context, halogen.RecordLessPage, *models.User) (schema.PageHeading, error) {
	return func(ctx context.Context, page halogen.RecordLessPage, _ *models.User) (schema.PageHeading, error) {
		if page == halogen.RecordLessPageIndex {
			return schema.PageHeading{Subheading: new(lang.Get(ctx, text))}, nil
		}
		return schema.PageHeading{}, nil
	}
}

// No tab of the whole shelf matches a post published 90 days ago, and the
// partners' feed and spreadsheet add new posts, so the archive's list has
// neither.
func archivedPosts(posts *Resource[models.Post]) *Resource[models.Post] {
	return posts.Clone().Slug("archived-posts").PluralModelLabel(i18n.LabelOf("archived posts")).NavigationLabel(i18n.LabelOf("Archived posts")).NavigationIcon(schema.IconArchive).WithoutCreatePage().PageHeadingFunc(postHeading("Published more than 90 days ago")).
		Table(postsTable).IndexHeaderActions().
		QueryFunc(func(_ context.Context, q *model.Builder[models.Post], u *models.User) (*model.Builder[models.Post], error) {
			if u.Role.IsWriter() {
				q = q.WhereEq("user_id", u.ID)
			}
			return q.WhereEq("published", true).Where("published_at", "<", time.Now().AddDate(0, 0, -90)), nil
		})
}
