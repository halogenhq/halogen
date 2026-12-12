package admin

import (
	"context"
	"fmt"

	"go.laravel.com/auth"
	"go.laravel.com/model"

	"halogenhq.dev/halogen"
	"halogenhq.dev/halogen/form"
	"halogenhq.dev/halogen/schema"
	"halogenhq.dev/halogen/table"

	"demo/models"
)

func moderateComments() auth.Ability[models.User] {
	return func(_ context.Context, user *models.User) error {
		if user.Role.CanModerate() {
			return nil
		}
		return auth.Deny("Only moderators and editors moderate comments.")
	}
}

func moderateComment(*models.Comment) auth.Ability[models.User] { return moderateComments() }

// Comments lists reader replies by arrival day for the publication's moderators.
func Comments() *halogen.Resource[models.Comment, models.User] {
	statuses := []schema.SelectOption{form.Option("pending", "Pending"), form.Option("approved", "Approved"), form.Option("spam", "Spam")}
	comments := halogen.NewResource[models.Comment, models.User]()
	return comments.
		TenantOwnershipThrough(func(c *models.Comment) **models.Post { return &c.Post }, func(p *models.Post) *int64 { return &p.PublicationID }).
		QueryFunc(func(q *model.Builder[models.Comment], _ *models.User) *model.Builder[models.Comment] {
			return q.WhereNull("deleted_at")
		}).
		NavigationBadgeFunc(func(ctx context.Context, _ *models.User) (*schema.NavigationBadge, error) {
			pending, err := comments.ScopedQuery(ctx).WhereEq("status", models.CommentStatusPending).Count(ctx)
			if err != nil || pending == 0 {
				return nil, err
			}
			return &schema.NavigationBadge{Label: fmt.Sprint(pending), Color: schema.ColorWarning}, nil
		}).
		RecordTitleAttribute(func(c *models.Comment) *string { return &c.AuthorName }).
		Policy(halogen.Policy[models.Comment, models.User]{
			ViewAny: func() auth.Ability[models.User] { return func(context.Context, *models.User) error { return nil } },
			Create:  moderateComments,
			Update:  moderateComment,
			Delete: func(*models.Comment) auth.Ability[models.User] {
				return func(context.Context, *models.User) error { return auth.Allow(false) }
			},
		}).
		Form(func(c *models.Comment) *form.Form {
			return form.New(
				form.NewSelect(&c.PostID).Relationship(&c.Post, "title").Label("Post").Searchable().Required(),
				form.NewTextInput(&c.AuthorName).Required().MaxLength(255),
				form.NewTextInput(&c.AuthorEmail).Email().Required(),
				form.NewMarkdownEditor(&c.Body).Required().MaxLength(10000).MaxHeight("32rem"),
				form.NewSelect(&c.Status).Options(statuses...).Required(),
				form.NewTextInput(&c.IPAddress).Label("IP address").ReadOnly(),
			)
		}).
		Table(func(c *models.Comment) *table.Table {
			return table.New(
				table.NewTextColumn(&c.AuthorName).Label("Author").Searchable().DescriptionFunc(func(comment *models.Comment) string { return comment.AuthorEmail }).CardTitle(),
				table.NewTextColumn(&c.Body).Searchable().Markdown().LineClamp(2).Grow().CardDescription(),
				table.NewSelectColumn(&c.Status).Options(statuses...).DisabledFunc(func(comment *models.Comment) bool { return comment.DeletedAt != nil }).Width("8rem").CardMeta(),
				table.NewTextColumn(&c.CreatedAt).Label("Received").Since().DateTimeTooltip().Sortable().CardMeta(),
			).Filters(table.NewRelationshipSelectFilter(&c.Post, "title").Label("Post").Searchable(), table.NewDateFilter(&c.CreatedAt).Label("Received").Time()).
				Tabs(table.NewTab("pending").Icon("clock").Filter(&c.Status, models.CommentStatusPending).BadgeCount().BadgeColor(schema.ColorWarning),
					table.NewTab("approved").Icon("check").Filter(&c.Status, models.CommentStatusApproved),
					table.NewTab("spam").Icon("shield-x").Filter(&c.Status, models.CommentStatusSpam).BadgeCount().BadgeColor(schema.ColorDanger)).
				DefaultSort(&c.CreatedAt, table.SortDirectionDesc).DefaultGroup(table.NewDateGroup(&c.CreatedAt).Label("Received").Descending()).
				EmptyStateHeading("No comments yet").EmptyStateDescription("Comments show here once a reader writes one.").EmptyStateIcon("message-square").
				WithoutSplitSearchTerms().InfiniteScroll().MaxSelectableRecords(500).RecordClick(schema.RecordClickSelect).Density(schema.TableDensityComfortable)
		})
}
