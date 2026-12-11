package admin

import (
	"context"
	"errors"
	"net/http"
	"strconv"
	"time"

	"go.laravel.com/auth"
	"go.laravel.com/date"
	"go.laravel.com/model"
	"go.laravel.com/web"

	"halogenhq.dev/halogen"
	"halogenhq.dev/halogen/form"
	"halogenhq.dev/halogen/schema"
	"halogenhq.dev/halogen/table"

	"demo/models"
	"demo/policies"
)

// Posts is each title's articles, from pitch to publication: a list that
// searches them by headline, sorts them, by stage and then the newest
// published until the editor sorts it otherwise, and filters them by stage
// and by whether they are published, and the form that writes them, its
// content in a wide column beside an aside of when and to whom readers see
// it and what search engines read, with its sections a click away. A new
// post's author is the staff member who creates it, which the edit page
// shows; an editor files a post under a section and its subsection, which
// a contributor sees but can't change, and tags it among the tags that a
// contributor can't list; a post needs its teaser before it's ready; only
// an editor publishes a contributor's post, only an editor pins one to the
// home page, only an admin sees what the magazine pays for it, and the
// canonical URL that an import sets stays as it is. Writers reach their own
// posts alone, and an editor and a writer who co-edit a post never
// overwrite each other's save, which each counts in lock_version. Two posts
// of a title never share an address: a save that would give a post another
// one's slug writes nothing, its tags included.
func Posts() *halogen.Resource[models.Post, models.User] {
	return halogen.NewResource[models.Post, models.User]().
		TenantOwnershipRelationship(func(p *models.Post) *int64 { return &p.PublicationID }).
		QueryFunc(func(query *model.Builder[models.Post], user *models.User) *model.Builder[models.Post] {
			if user.Role.IsWriter() {
				return query.Where("user_id", "=", user.ID)
			}
			return query
		}).
		Version(func(p *models.Post) *int64 { return &p.LockVersion }).
		// The model's hooks derive the slug from the title as they write, so
		// only the saved post tells whether it's taken.
		AfterCreate(uniqueSlug).
		AfterSave(uniqueSlug).
		Policy(halogen.Policy[models.Post, models.User]{
			ViewAny: policies.ViewAnyPosts,
			Create:  policies.CreatePost,
			View:    policies.ViewPost,
			Update:  policies.UpdatePost,
			Delete:  policies.DeletePost,
		}).
		Form(func(p *models.Post) *form.Form {
			return form.New(
				// The policy sees a post as it was before the write, so it
				// can't stop a writer from naming someone else.
				form.NewHidden(&p.UserID).FillOnCreateFunc(func(ctx context.Context) (int64, error) {
					return auth.User[models.User](ctx).ID, nil
				}),
				// Side by side once the form has 48 rem: the aside's 320 px
				// leave the writing column a readable measure.
				form.NewFlex().From(schema.ContainerSize3XL).Schema(
					form.NewSection("Content").Schema(
						form.NewSelect(&p.UserID).Relationship(&p.User, "name").Label("Author").HiddenOn(halogen.OperationCreate).ReadOnly(),
						form.NewTextInput(&p.Title).Required().MaxLength(255).Autofocus(),
						form.NewGrid().Schema(
							form.NewToggleButtons(&p.Stage).
								EnumOptions(workflow...).
								Colors(stageColors()).
								Icons(stageIcons()).
								Default(models.StageDraft).
								Grouped(),
							form.NewBelongsToManySelect(&p.Tags, "name"),
						),
						// An editor files a contributor's post: they see its
						// category but list none to choose.
						form.NewGrid().Schema(
							form.NewSelect(&p.CategoryID).Relationship(&p.Category, "name").Label("Category").EditableFor(policies.ViewAnyCategories),
							form.NewSelect(&p.SubcategoryID).Label("Subcategory").OptionsFunc(subcategories, &p.CategoryID).EditableFor(policies.ViewAnyCategories),
						),
						form.NewTextarea(&p.Excerpt).
							Rows(3).
							Autosize().
							MaxLength(500).
							RequiredIf(&p.Stage, models.StageReady).
							HelperText("The teaser under the headline, which a post needs before it's ready.").
							BelowContent(form.NewCharacterCountSlot()).
							ColumnSpanFull(),
						form.NewTextInput(&p.ReadingTime).MinValue(1).MaxValue(600).Suffix("min"),
						// Đồng, read and grouped as the staff member's
						// language writes them.
						form.NewTextInput(&p.Fee).
							Money("VND").
							MinValue(0).
							HelperText("What the magazine pays a freelance writer.").
							VisibleFor(policies.ViewFee),
					),
					form.NewGroup().WithoutGrow().Schema(
						form.NewSection("Publishing").
							Description("When and to whom readers see the post.").
							Icon("send").
							Compact().
							Collapsible().
							Schema(
								form.NewToggle(&p.Published).
									OnIcon("eye").
									OffIcon("eye-off").
									OnColor(schema.ColorSuccess).
									EditableFor(policies.PublishPosts),
								form.NewDateTimePicker(&p.PublishedAt).
									MinDate(date.Date{Year: 2019, Month: time.April, Day: 1}).
									VisibleWhen(form.Field(&p.Published).IsTrue()).
									EditableFor(policies.PublishPosts),
								form.NewDatePicker(&p.ExpiresOn).HelperText("The last day the post is shown."),
								form.NewRadio(&p.Visibility).
									EnumOptions(models.VisibilityPublic, models.VisibilityMembers, models.VisibilityPrivate).
									Descriptions(visibilityDescriptions()).
									Default(models.VisibilityPublic).
									Inline(),
								form.NewRadio(&p.CommentsEnabled).Boolean().Default(true).Label("Comments"),
								form.NewCheckbox(&p.Featured).
									HelperText("Pin the post to the top of the home page.").
									VisibleFor(policies.FeaturePosts),
							),
						form.NewSection("Search engines").
							Icon("search").
							Compact().
							Collapsed().
							Schema(
								form.NewTextInput(&p.SEOTitle).
									Label("SEO title").
									DeriveFrom(&p.Title, schema.DeriveTransformCopy).
									MaxLength(255).
									HelperText("Follows the title until edited."),
								form.NewTextInput(&p.CanonicalURL).
									Label("Canonical URL").
									URL().
									Disabled().
									Hint(form.Markdown("Set on **import**")).
									HintColor(schema.ColorInfo).
									HintIcon("lock").
									HintIconTooltip("An imported post points search engines at the address where it first ran."),
							),
					),
				),
			).TableOfContents()
		}).
		Table(func(p *models.Post) *table.Table {
			return table.New(
				table.NewTextColumn(&p.ID).Label("ID").Sortable(),
				table.NewTextColumn(&p.Title).Sortable().Searchable(),
				table.NewTextColumn(&p.Slug),
				table.NewTextColumn(&p.Stage),
				table.NewTextColumn(&p.PublishedAt).Sortable(),
				table.NewTextColumn(&p.CreatedAt).Label("Created").Sortable(),
			).Filters(
				table.NewTernaryFilter(&p.Published),
				table.NewSelectFilter(&p.Stage).Options(stages()...).Multiple().Placeholder("Any stage"),
			).DefaultSortBy(
				table.NewSort(&p.Stage, table.SortDirectionAsc),
				table.NewSort(&p.PublishedAt, table.SortDirectionDesc),
			)
		})
}

// uniqueSlug refuses a post whose address another post of its title has.
func uniqueSlug(ctx context.Context, post *models.Post) error {
	taken, err := model.Query[models.Post]().
		WhereEq("publication_id", post.PublicationID).
		WhereEq("slug", post.Slug).
		Where("id", "!=", post.ID).
		Exists(ctx)
	if err != nil || !taken {
		return err
	}

	return web.Errorf(http.StatusConflict, "Another post already has the address \"%s\". Choose another title.", post.Slug)
}

// subcategories returns the children of the post's section, which its
// subsection is one of, among the sections of the request's title.
func subcategories(ctx context.Context, parents []string) ([]schema.SelectOption, error) {
	title, ok := halogen.TenantKey[int64](ctx)
	if !ok {
		return nil, errors.New("a post's subsections are those of the request's title, which it names")
	}
	options := []schema.SelectOption{}
	if parents[0] == "" {
		return options, nil
	}
	children, err := model.Query[models.Category]().
		WhereEq("publication_id", title).
		WhereEq("parent_id", parents[0]).
		OrderBy("name").
		Get(ctx)
	if err != nil {
		return nil, err
	}
	for _, child := range children {
		options = append(options, form.Option(strconv.FormatInt(child.ID, 10), child.Name))
	}

	return options, nil
}

// workflow is the posts' stages, in the workflow's order.
var workflow = []models.Stage{models.StagePitch, models.StageDraft, models.StageInReview, models.StageReady}

// stages returns the options of the posts' stages, in the workflow's order.
func stages() []schema.SelectOption {
	var options []schema.SelectOption
	for _, stage := range workflow {
		options = append(options, form.Option(string(stage), stage.Label()))
	}

	return options
}

// stageColors returns the color of each stage's button, by its value.
func stageColors() map[string]schema.Color {
	colors := map[string]schema.Color{}
	for _, stage := range workflow {
		colors[string(stage)] = stage.Color()
	}

	return colors
}

// stageIcons returns the icon of each stage's button, by its value.
func stageIcons() map[string]schema.Icon {
	icons := map[string]schema.Icon{}
	for _, stage := range workflow {
		icons[string(stage)] = stage.Icon()
	}

	return icons
}

// visibilityDescriptions returns who reads a post of each visibility, by its
// value.
func visibilityDescriptions() map[string]string {
	descriptions := map[string]string{}
	for _, visibility := range []models.Visibility{models.VisibilityPublic, models.VisibilityMembers, models.VisibilityPrivate} {
		descriptions[string(visibility)] = visibility.Description()
	}

	return descriptions
}
