package write

import (
	"context"
	"net/http"
	"strconv"

	"go.laravel.com/auth"
	"go.laravel.com/model"
	"go.laravel.com/web"

	"halogenhq.dev/halogen"
	"halogenhq.dev/halogen/action"
	"halogenhq.dev/halogen/form"
	"halogenhq.dev/halogen/schema"
	"halogenhq.dev/halogen/table"

	"demo/admin"
	"demo/models"
	"demo/policies"
)

// maxDrafts is how many unpublished posts a writer keeps at once, as many as
// in /admin.
const maxDrafts = 20

// starts are the stages a writer starts a post at: the editors take it on
// from there.
var starts = []models.Stage{models.StagePitch, models.StageDraft}

// Drafts returns a contributor's own pitches and drafts in the portal,
// under the publication they write for: the posts that the editors haven't
// published yet, from the idea they pitch to the draft that the editors
// review. A draft goes to the editors from the primary button of its edit
// page. Its labels, its fields', its columns' and its button's come from the
// Portal catalog, in the writer's language.
func Drafts() *halogen.Resource[models.Post, models.User] {
	return halogen.NewResource[models.Post, models.User]().
		Slug("drafts").
		TenantOwnershipRelationship(func(p *models.Post) *int64 { return &p.PublicationID }).
		Policy(halogen.Policy[models.Post, models.User]{
			ViewAny: policies.ViewAnyPosts,
			Create:  policies.CreatePost,
			View:    policies.ViewPost,
			Update:  policies.UpdatePost,
			Delete:  policies.DeletePost,
		}).
		ModelLabel(Words.Label(PortalPost)).
		PluralModelLabel(Words.Label(PortalPosts)).
		NavigationLabel(Words.Label(PortalMyPosts)).
		NavigationIcon("pen-line").
		NavigationSort(1).
		Version(func(p *models.Post) *int64 { return &p.LockVersion }).
		RecordTitleAttribute(func(p *models.Post) *string { return &p.Title }).
		// The writer's own posts that aren't out yet. A published post
		// belongs to the editors, in /admin.
		QueryFunc(func(query *model.Builder[models.Post], user *models.User) *model.Builder[models.Post] {
			return query.WhereEq("user_id", user.ID).WhereEq("published", false)
		}).
		BeforeCreate(capDrafts).
		AfterCreate(uniqueSlug).
		AfterSave(uniqueSlug).
		// A writer pitches an idea or starts a draft; an editor commissions a
		// pitch and reviews a draft in /admin.
		Form(func(p *models.Post) *form.Form {
			return form.New(
				form.NewHidden(&p.UserID).FillOnCreateFunc(func(ctx context.Context) (int64, error) {
					return auth.User[models.User](ctx).ID, nil
				}),
				form.NewTextInput(&p.Title).Label(Words.Label(PortalTitle)).Required().MaxLength(255).Autofocus(),
				form.NewToggleButtons(&p.Stage).
					Label(Words.Label(PortalStage)).
					EnumOptions(starts...).
					Colors(stageColors()).
					Icons(stageIcons()).
					Default(models.StagePitch).
					Grouped().
					HiddenOn(halogen.OperationEdit),
				form.NewTextarea(&p.Excerpt).Label(Words.Label(PortalExcerpt)).Rows(3).Autosize().MaxLength(500),
				// The article's images stay on the private disk beside those
				// that the editors attach in /admin.
				form.NewRichEditor(&p.Content).
					Label(Words.Label(PortalContent)).
					FileAttachmentsDisk("local").
					FileAttachmentsDirectory("posts"),
			)
		}).
		Table(func(p *models.Post) *table.Table {
			return table.New(
				table.NewTextColumn(&p.Title).Label(Words.Label(PortalTitle)).Description(&p.Excerpt).Searchable().Sortable().CardTitle(),
				table.NewTextColumn(&p.Stage).Label(Words.Label(PortalStage)).Badge().Labels(stageLabels()...).Colors(stageValueColors()...).CardBadge(),
				table.NewTextColumn(&p.UpdatedAt).Label(Words.Label(PortalUpdated)).Since().Sortable().CardMeta(),
			).DefaultSort(&p.UpdatedAt, table.SortDirectionDesc)
		}).
		// The draft goes to the editors from the primary button of its edit
		// page, in the portal's words, under the same rule, confirmation and
		// toast as from its row in /admin.
		EditHeaderActions(
			action.NewDeleteAction(),
			action.NewRecordAction(admin.SubmitForReview{}).Label(Words.Label(PortalSubmitForReview)).Button().Color(schema.ColorPrimary),
		)
}

// capDrafts keeps a writer to as many unpublished posts here as in /admin.
func capDrafts(ctx context.Context) error {
	user := auth.User[models.User](ctx)
	drafts, err := model.Query[models.Post]().WhereEq("user_id", user.ID).WhereEq("published", false).Count(ctx)
	if err != nil {
		return err
	}
	if drafts >= maxDrafts {
		return web.Errorf(http.StatusConflict, "%s", Words.MessageWith(ctx, PortalTooManyDrafts, map[string]string{"count": strconv.Itoa(drafts)}))
	}

	return nil
}

// uniqueSlug refuses a post whose slug, which the model's hooks derive from
// its title and the website addresses it by, another post has: only the
// saved draft tells, and the panel's transaction rolls the save back.
func uniqueSlug(ctx context.Context, post *models.Post) error {
	taken, err := model.Query[models.Post]().WhereEq("slug", post.Slug).Where("id", "!=", post.ID).Exists(ctx)
	if err != nil {
		return err
	}
	if taken {
		return web.Errorf(http.StatusConflict, "%s", Words.MessageWith(ctx, PortalSlugTaken, map[string]string{"slug": post.Slug}))
	}

	return nil
}

// stageColors returns the color of each starting stage's button, by its
// value.
func stageColors() map[string]schema.Color {
	colors := map[string]schema.Color{}
	for _, stage := range starts {
		colors[string(stage)] = stage.Color()
	}

	return colors
}

// stageIcons returns the icon of each starting stage's button, by its value.
func stageIcons() map[string]schema.Icon {
	icons := map[string]schema.Icon{}
	for _, stage := range starts {
		icons[string(stage)] = stage.Icon()
	}

	return icons
}

// workflow is every stage of a post, whose badge the list shows.
var workflow = []models.Stage{models.StagePitch, models.StageDraft, models.StageInReview, models.StageReady}

// stageLabels returns the name of each stage, by its value.
func stageLabels() []schema.ValueLabel {
	labels := make([]schema.ValueLabel, len(workflow))
	for i, stage := range workflow {
		labels[i] = table.ValueLabel(string(stage), stage.Label())
	}

	return labels
}

// stageValueColors returns the color of each stage's badge, by its value.
func stageValueColors() []schema.ValueColor {
	colors := make([]schema.ValueColor, len(workflow))
	for i, stage := range workflow {
		colors[i] = table.ValueColor(string(stage), stage.Color())
	}

	return colors
}
