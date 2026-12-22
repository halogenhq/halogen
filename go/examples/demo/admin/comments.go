package admin

import (
	"context"
	"strconv"
	"time"

	"go.laravel.com/db"
	"go.laravel.com/model"

	"halogenhq.dev/halogen"
	"halogenhq.dev/halogen/action"
	"halogenhq.dev/halogen/ai"
	"halogenhq.dev/halogen/api"
	"halogenhq.dev/halogen/entries"
	"halogenhq.dev/halogen/form"
	"halogenhq.dev/halogen/i18n"
	"halogenhq.dev/halogen/schema"
	"halogenhq.dev/halogen/table"
	"halogenhq.dev/halogen/widgets"

	"demo/admin/newsroom"
	"demo/events"
	"demo/models"
	"demo/policies"
)

var moderation = []models.CommentStatus{models.CommentStatusPending, models.CommentStatusApproved, models.CommentStatusSpam}

// Comments is the moderation queue for the current title's posts, whose
// comments belong to the title of their post. Its Comments badge counts
// those that wait for a moderator.
func Comments() *Resource[models.Comment] {
	comments := panels.NewResource[models.Comment]()
	waiting := func(ctx context.Context, _ *models.User) (*schema.NavigationBadge, error) {
		query, err := comments.ScopedQuery(ctx)
		if err != nil {
			return nil, err
		}
		n, err := query.WhereEq("status", models.CommentStatusPending).Count(ctx)
		if err != nil || n == 0 {
			return nil, err
		}
		return &schema.NavigationBadge{Label: strconv.Itoa(n), Color: schema.ColorWarning}, nil
	}
	return comments.
		ModelLabel(newsroom.Words.Label("comments.model")).
		PluralModelLabel(newsroom.Words.Label("comments.plural")).
		NavigationLabel(newsroom.Words.Label("comments.navigation")).
		TenantOwnershipRelationship(func(c *models.Comment) **models.Post { return &c.Post }).
		SoftDeletes(func(c *models.Comment) **time.Time { return &c.DeletedAt }).
		// Two moderators work the queue at once, and an edit never undoes a colleague's decision.
		Version(func(c *models.Comment) *int64 { return &c.LockVersion }).
		NavigationGroup(deskNewsroom).NavigationIcon(schema.IconMessageSquare).NavigationSort(2).
		NavigationBadgeFunc(waiting).
		Policy(Policy[models.Comment]{
			Owner:   "CommentPolicy",
			ViewAny: policies.ViewAnyComments, Create: policies.CreateComment, Update: policies.ModerateComment, Delete: policies.ModerateComment, Restore: policies.RestoreComment, ForceDelete: policies.ForceDeleteComment,
		}).
		// A moderator clears the pending queue with an AI client, approving
		// and flagging comments a page at a time, and deleting the spam once
		// they confirm. A reader's email stays with the moderators.
		AI(func(c *models.Comment) *ai.Access {
			return ai.NewReadAccess().Update().Delete().BulkAction[ApproveSelected]().BulkAction[MarkSelectedAsSpam]().BulkAction[action.DeleteBulkAction]().
				WithoutFields(&c.AuthorEmail)
		}).
		// A moderator's hourly script, on her personal access token, approves
		// the pending comments of trusted readers in one call and flags the
		// rest.
		API(func(*models.Comment) *api.Access {
			return api.NewReadAccess().BulkAction[ApproveSelected]().BulkAction[MarkSelectedAsSpam]()
		}).
		// A comment reads with its post, which its title names.
		QueryFunc(func(_ context.Context, query *model.Builder[models.Comment], _ *models.User) *model.Builder[models.Comment] {
			return query.With("post")
		}).
		RecordTitleAttribute(func(c *models.Comment) *string { return &c.AuthorName }).
		RecordTitleFunc(commentTitle).
		Form(func(c *models.Comment) *form.Form {
			return form.New(
				// The magazine has thousands of posts, so a moderator searches
				// them, or narrows their own table by author, section and date.
				form.NewSelect(&c.PostID).Relationship(&c.Post, "title").Label(newsroom.Words.Label("comments.post")).Searchable().TableSelect().Required(),
				form.NewTextInput(&c.AuthorName).Required().MaxLength(255),
				form.NewTextInput(&c.AuthorEmail).Email().Required(),
				form.NewMarkdownEditor(&c.Body).Required().MaxLength(10000).
					ToolbarButtons(
						[]schema.MarkdownEditorTool{schema.MarkdownEditorToolBold, schema.MarkdownEditorToolItalic, schema.MarkdownEditorToolLink},
						[]schema.MarkdownEditorTool{schema.MarkdownEditorToolBlockquote, schema.MarkdownEditorToolCodeBlock, schema.MarkdownEditorToolBulletList, schema.MarkdownEditorToolOrderedList},
						[]schema.MarkdownEditorTool{schema.MarkdownEditorToolAttachFiles},
						[]schema.MarkdownEditorTool{schema.MarkdownEditorToolUndo, schema.MarkdownEditorToolRedo},
					).
					FileAttachmentsDirectory("comments").MaxHeight("32rem"),
				form.NewSelect(&c.Status).EnumOptions(moderation...).Required(),
				form.NewTextInput(&c.IPAddress).Label(newsroom.Words.Label("comments.ip_address")).ReadOnly(),
			)
		}).
		// The queue picks up new comments while a moderator works through it:
		// a reader's comment as the website announces it, the other
		// moderators' work as they save it, or where no Reverb server reaches
		// the panel, a poll every 30 seconds, which a moderator pauses. A
		// row's chevron opens the whole comment under it.
		Table(func(c *models.Comment) *table.Table {
			return table.New(
				table.NewTextColumn(&c.AuthorName).Label(newsroom.Words.Label("comments.author")).Searchable().Description(&c.AuthorEmail).CardTitle(),
				table.NewTextColumn(&c.Body).Searchable().Markdown().LineClamp(2).Grow().CardDescription(),
				// What the comment answers, whose headline, stage and writer open
				// beside it before a moderator approves it.
				table.NewRelationshipTextColumn(&c.Post, "title").Label(newsroom.Words.Label("comments.post")).Limit(40).
					PeekFunc(func(p *models.Post) *entries.Peek {
						return entries.NewPeek(&p.Title, &p.Stage).Relationship(&p.User, "name")
					}).CardMeta(),
				table.NewSelectColumn(&c.Status).EnumOptions(moderation...).DisabledFunc(func(c *models.Comment) bool { return c.DeletedAt != nil }).Width("8rem").CardMeta(),
				table.NewTextColumn(&c.CreatedAt).Label(newsroom.Words.Label("comments.received")).Since().DateTimeTooltip().Sortable().CardMeta().
					Summarize(table.NewCount().Label(newsroom.Words.Label("comments.count"))),
			).RecordActionsPosition(schema.RecordActionsPositionBeforeColumns).Filters(
				table.NewRelationshipSelectFilter(&c.Post, "title").Label(newsroom.Words.Label("comments.post")).Searchable(),
				table.NewDateFilter(&c.CreatedAt).Label(newsroom.Words.Label("comments.received")).Time(),
				table.NewTrashedFilter().Label(newsroom.Words.Label("comments.deleted")),
			).Tabs(
				table.NewTab("pending").Label(newsroom.Words.Label("comments.tab_pending")).Icon(schema.IconClock).Filter(&c.Status, models.CommentStatusPending).BadgeCount().BadgeColor(schema.ColorWarning),
				table.NewTab("approved").Label(newsroom.Words.Label("comments.tab_approved")).Icon(schema.IconCheck).Filter(&c.Status, models.CommentStatusApproved),
				table.NewTab("spam").Label(newsroom.Words.Label("comments.tab_spam")).Icon(schema.IconShieldX).Filter(&c.Status, models.CommentStatusSpam).BadgeCount().BadgeColor(schema.ColorDanger),
			).DefaultSort(&c.CreatedAt, table.SortDirectionDesc).
				// The queue by the day each comment arrived, the newest day first,
				// each day with how many of its comments the tab holds, those that
				// the moderator hasn't reached yet too.
				DefaultGroup(table.NewDateGroup(&c.CreatedAt).Label(newsroom.Words.Label("comments.received")).Descending()).
				EmptyStateHeading(newsroom.Words.Label("comments.empty_heading")).EmptyStateDescription(newsroom.Words.Label("comments.empty_description")).EmptyStateIcon(schema.IconMessageSquare).
				LiveOnChannel[events.CommentPosted]("comments.{tenant}").Poll(30 * time.Second).PollingToggle().
				WithoutSplitSearchTerms().InfiniteScroll().MaxSelectableRecords(500).RecordClick(schema.RecordClickSelect).
				Expand(entries.New(entries.NewTextEntry(&c.Body).Label(newsroom.Words.Label("comments.comment")))).ExpandSingle().
				Density(schema.TableDensityComfortable).
				RecordColorFunc(func(c *models.Comment) schema.Color {
					if c.Status == models.CommentStatusSpam {
						return schema.ColorDanger
					}
					return ""
				})
		}).
		// A moderator who opened the list on another tab, or searched it, gets back to the queue with its
		// count from the header.
		IndexHeaderActions(action.NewResourceURLAction("Pending").Label(newsroom.Words.Label("comments.pending")).
			URLFunc(func(ctx context.Context, _ *models.User) (string, error) {
				return widgets.NewListURL(comments).Tab("pending").URL(ctx)
			}).
			VisibleFor(policies.CreateComment).
			CountBadgeFunc(waiting)).
		RecordActions(action.NewActionGroup(action.NewRecordAction(Approve{}), action.NewRecordAction(MarkAsSpam{})).ButtonGroup(),
			action.NewActionGroup(action.NewEditAction(), action.NewDeleteAction(), action.NewRestoreAction(), action.NewForceDeleteAction())).
		// A long comment is judged on its page, with its post and its sender in view, and the next one of the tab is a
		// key away.
		EditHeaderActions(action.NewRecordAction(Approve{}).Button(), action.NewRecordAction(MarkAsSpam{}).Button(), action.NewViewAction(), action.NewDeleteAction()).
		ToolbarActions(action.NewActionGroup(action.NewBulkAction(ApproveSelected{}), action.NewBulkAction(MarkSelectedAsSpam{}), action.NewDeleteBulkAction(), action.NewRestoreBulkAction(), action.NewForceDeleteBulkAction()))
}

// A reader's name alone doesn't tell one comment from another. A comment read without its post, as a save leaves it, goes
// by its reader's name.
func commentTitle(ctx context.Context, comment *models.Comment) string {
	if comment.Post == nil {
		return comment.AuthorName
	}

	return newsroom.Words.MessageWith(ctx, "comments.title", map[string]string{"author": comment.AuthorName, "post": comment.Post.Title})
}

// PostComments moderates a single thread under its post.
func PostComments() *halogen.RelationManager[models.Post, models.Comment, models.User] {
	return panels.NewRelationManager(func(p *models.Post) *[]models.Comment { return &p.Comments }).
		Title(newsroom.Words.Label("posts.comments")).
		Icon(schema.IconMessageSquare).RecordTitleAttribute(func(c *models.Comment) *string { return &c.AuthorName }).
		Form(func(c *models.Comment) *form.Form {
			return form.New(form.NewTextInput(&c.AuthorName).Label(newsroom.Words.Label("comments.author")).Required().MaxLength(255), form.NewMarkdownEditor(&c.Body).Required())
		}).
		Table(func(c *models.Comment) *table.Table {
			return table.New(
				table.NewTextColumn(&c.AuthorName).Label(newsroom.Words.Label("comments.author")).Searchable(),
				table.NewTextColumn(&c.Body).Searchable().Markdown().LineClamp(2).Grow(),
				table.NewTextColumn(&c.Status).Badge().Labels(moderationLabels()...).Colors(moderationColors()...),
				table.NewTextColumn(&c.CreatedAt).Label(newsroom.Words.Label("comments.received")).Since().Sortable(),
			).Filters(table.NewSelectFilter(&c.Status).EnumOptions(moderation...))
		}).
		HeaderActions().RecordActions(action.NewRecordAction(Approve{}), action.NewRecordAction(MarkAsSpam{}), action.NewDeleteAction()).ToolbarActions()
}

func moderationLabels() []i18n.ValueLabel {
	labels := make([]i18n.ValueLabel, len(moderation))
	for i, status := range moderation {
		labels[i] = table.ValueLabel(string(status), status.Label())
	}

	return labels
}

func moderationColors() []schema.ValueColor {
	colors := make([]schema.ValueColor, len(moderation))
	for i, status := range moderation {
		colors[i] = table.ValueColor(string(status), status.Color())
	}

	return colors
}

type moderate struct{}

// Authorize checks the moderation policy on each selected comment.
func (moderate) Authorize(ctx context.Context, u *models.User, c *models.Comment) error {
	return policies.ModerateComment(c)(ctx, u)
}

func decision(d *action.Definition[models.Comment, struct{}], status models.CommentStatus) *action.Definition[models.Comment, struct{}] {
	d.VisibleFunc(func(c *models.Comment) bool { return c.Status != status }).
		Optimistic(func(c *models.Comment) *action.RowPatch { return action.NewRowPatch().Set(&c.Status, status) })
	if status == models.CommentStatusApproved {
		return d.Label(newsroom.Words.Label("comments.approve")).Undoable()
	}
	return d.Label(newsroom.Words.Label("comments.mark_as_spam"))
}

// Approve shows a comment on the website, from the comment queue or a
// post's comments, once the moderator has read it whole in the modal, which
// the row cuts short. A comment that a colleague moderated since the queue
// loaded keeps their decision.
type Approve struct{ moderate }

// Definition shows the comment and when it was posted in the modal, and
// offers to undo an approval.
func (Approve) Definition(d *action.Definition[models.Comment, struct{}]) *action.Definition[models.Comment, struct{}] {
	return decision(d, models.CommentStatusApproved).Icon(schema.IconCheck).Color(schema.ColorSuccess).IconButton().Tooltip(newsroom.Words.Label("comments.approve_tooltip")).
		ModalHeadingFunc(func(_ context.Context, c *models.Comment) i18n.Label {
			return newsroom.Words.LabelWith("comments.approve_heading", map[string]string{"author": c.AuthorName})
		}).
		Content(func(c *models.Comment) *entries.Infolist {
			return entries.New(
				entries.NewTextEntry(&c.Body).HiddenLabel(),
				entries.NewTextEntry(&c.CreatedAt).Label(newsroom.Words.Label("comments.posted")).Since(),
			)
		}).
		ModalSubmitActionLabel(newsroom.Words.Label("comments.approve")).ModalIcon(schema.IconCheck).ModalIconColor(schema.ColorSuccess).
		KeyBindings(action.NewKeyBinding(action.KeyA)).
		RequiresVersion()
}

// Handle publishes the reader's comment.
func (Approve) Handle(ctx context.Context, c *models.Comment, _ *models.User, _ struct{}) (*action.Result, error) {
	return action.Success(newsroom.Words.Message(ctx, "comments.approved")), model.Update(ctx, c, db.Values{"status": models.CommentStatusApproved, "lock_version": nextVersion})
}

// ApproveSelected publishes a selection.
type ApproveSelected struct{ moderate }

// Definition offers one undo for the selection.
func (ApproveSelected) Definition(d *action.Definition[models.Comment, struct{}]) *action.Definition[models.Comment, struct{}] {
	return decision(d, models.CommentStatusApproved)
}

// Handle publishes one selected comment.
func (ApproveSelected) Handle(ctx context.Context, c *models.Comment, _ *models.User, _ struct{}) error {
	return model.Update(ctx, c, db.Values{"status": models.CommentStatusApproved, "lock_version": nextVersion})
}

// MarkAsSpam removes a comment from public view.
type MarkAsSpam struct{ moderate }

// Definition hides the action on spam, and sets it apart from a deletion
// in the warning color.
func (MarkAsSpam) Definition(d *action.Definition[models.Comment, struct{}]) *action.Definition[models.Comment, struct{}] {
	return decision(d, models.CommentStatusSpam).Icon(schema.IconShieldX).Color(schema.ColorWarning).IconButton().Tooltip(newsroom.Words.Label("comments.mark_as_spam_tooltip"))
}

// Handle marks one comment as spam.
func (MarkAsSpam) Handle(ctx context.Context, c *models.Comment, _ *models.User, _ struct{}) (*action.Result, error) {
	return action.Success(newsroom.Words.Message(ctx, "comments.marked_as_spam")), model.Update(ctx, c, db.Values{"status": models.CommentStatusSpam, "lock_version": nextVersion})
}

// MarkSelectedAsSpam clears spam from the queue.
type MarkSelectedAsSpam struct{ moderate }

// Definition hides the action on spam.
func (MarkSelectedAsSpam) Definition(d *action.Definition[models.Comment, struct{}]) *action.Definition[models.Comment, struct{}] {
	return decision(d, models.CommentStatusSpam)
}

// Handle marks one selected comment as spam.
func (MarkSelectedAsSpam) Handle(ctx context.Context, c *models.Comment, _ *models.User, _ struct{}) error {
	return model.Update(ctx, c, db.Values{"status": models.CommentStatusSpam, "lock_version": nextVersion})
}
