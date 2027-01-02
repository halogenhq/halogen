package admin

import (
	"context"
	"errors"
	"fmt"
	"net/http"
	"strconv"
	"strings"
	"time"

	laravel "go.laravel.com"
	"go.laravel.com/auth"
	"go.laravel.com/date"
	"go.laravel.com/db"
	"go.laravel.com/httpclient"
	"go.laravel.com/lang"
	"go.laravel.com/model"
	"go.laravel.com/rate"
	"go.laravel.com/urls"
	"go.laravel.com/web"

	"halogenhq.dev/halogen"
	"halogenhq.dev/halogen/action"
	"halogenhq.dev/halogen/ai"
	"halogenhq.dev/halogen/api"
	"halogenhq.dev/halogen/entries"
	"halogenhq.dev/halogen/export"
	"halogenhq.dev/halogen/form"
	"halogenhq.dev/halogen/imports"
	"halogenhq.dev/halogen/schema"
	"halogenhq.dev/halogen/table"
	"halogenhq.dev/halogen/tenancy"
	"halogenhq.dev/halogen/widgets"

	"demo/models"
	"demo/policies"
	"demo/services"
)

// Posts is each title's articles, from pitch to publication: a list that
// searches them by headline and author, sorts them, by stage and then the
// newest published until the editor sorts it otherwise, filters them by
// stage, author, section, reading time, comments and whether they are
// published or the user's own, and opens on the editors' review queue or the
// scheduled posts, each tab with its count; and the form that writes them,
// its content in a wide column beside an aside of when and to whom readers
// see it and what search engines read, with its sections a click away. A new
// post's author is the staff member who creates it, which the edit page
// shows; an editor files a post under a section and its subsection, which a
// contributor sees but can't change, and tags it among the tags that a
// contributor can't list; a post needs its teaser before it's ready; only an
// editor publishes a contributor's post, only an editor pins one to the home
// page, only an admin sees what the magazine pays for it, and the canonical
// URL that an import sets stays as it is. Writers reach their own posts
// alone, and an editor and a writer who co-edit a post never overwrite each
// other's save, which each counts in lock_version. A post published without
// a date goes out at once, and a save of a live post tells whoever saved it
// that readers see it at once. Two posts of a title never share an address:
// a save that would give a post another one's slug writes nothing, its tags
// included. A post's writer and the editors talk it over in its review
// thread, which the board and the moderators read. A writer starts no post
// past MaxDrafts unpublished ones. A moderator who reads a post files a
// comment on it through comments, the panel's own, and the staff who list the
// tags open tags, which the sidebar leaves out, from the list's header.
func Posts(comments *Resource[models.Comment], tags *Resource[models.Tag]) *Resource[models.Post] {
	posts := panels.NewResource[models.Post]()

	return posts.
		TenantOwnershipRelationship(func(p *models.Post) *int64 { return &p.PublicationID }).
		QueryFunc(func(_ context.Context, query *model.Builder[models.Post], user *models.User) (*model.Builder[models.Post], error) {
			// The list colors each post's section.
			query = query.With("category")
			if user.Role.IsWriter() {
				return query.Where("user_id", "=", user.ID), nil
			}
			return query, nil
		}).
		Version(func(p *models.Post) *int64 { return &p.LockVersion }).
		// A writer's edit saves itself once they pause, and an editor's save
		// between two of them conflicts as a save by hand would.
		Autosave(5*time.Second).
		GloballySearchableAttributes(func(p *models.Post) []any { return []any{&p.Title, &p.Excerpt} }).ModifyGlobalSearchQueryFunc(searchPosts).GlobalSearchResultDetailsFunc(searchPostDetails).
		RecordTitleAttribute(func(p *models.Post) *string { return &p.Title }).
		MutateBeforeFill(fillReadingTime).
		MutateBeforeCreate(func(_ context.Context, data *form.FormData[models.Post]) error {
			publishNow(data)
			return nil
		}).
		MutateBeforeSave(func(_ context.Context, data *form.FormData[models.Post], _ *models.Post) error {
			publishNow(data)
			return nil
		}).
		BeforeCreate(capDrafts).
		// The model's hooks derive the slug from the title as they write, so
		// only the saved post tells whether it's taken.
		AfterCreate(uniqueSlug).
		AfterSave(reindexAfterSave).
		SavedNotificationFunc(func(ctx context.Context, post *models.Post) (*halogen.Notification, error) {
			return savedPost(ctx, posts, post), nil
		}).
		// An editor asks an AI client to triage the review desk: it reads
		// the posts, assigns the editor where the model's hooks allow it,
		// tags them, and publishes the ready ones, as Publish's tool tells
		// it in the newsroom's words. Writers' fees never reach an AI
		// client, even an admin's.
		AI(func(p *models.Post) *ai.Access {
			publish := ai.NewActionTool().
				Description("Publishes the post for readers: now, or at `published_at` when the editor gives a time.")
			return ai.NewReadAccess().
				Description("The magazine's articles, from a writer's draft through review to publication.").
				Update().
				ActionWith[Publish](publish).
				BulkAction[PublishSelected]().
				RelationManager(&p.Tags).
				WithoutFields(&p.Fee).
				// Bao reads the answers too, and nobody but an admin sees what a writer earns.
				DiscussionFields(&p.Title, &p.Stage, &p.Excerpt)
		}).
		// The newsroom's weekly digest script lists the week's published
		// posts by category, and its search-engine script rewrites a post's
		// SEO title, both without the writers' fees.
		API(func(p *models.Post) *api.Access { return api.NewReadAccess().Update().WithoutFields(&p.Fee) }).
		Policy(Policy[models.Post]{
			Owner:   "PostPolicy",
			ViewAny: policies.ViewAnyPosts,
			Create:  policies.CreatePost,
			View:    policies.ViewPost,
			Update:  policies.UpdatePost,
			Delete:  policies.DeletePost,
			// Editors share their views of the posts with the newsroom.
			ShareViews: policies.ShareViewsOfPosts,
			Discuss:    policies.DiscussPost,
		}).
		Discussions().
		// An editor puts back a headline or a teaser that a later edit spoiled, from the post's timeline.
		Restorable().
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
					form.NewGroup().Schema(
						form.NewSection("Content").Schema(
							form.NewTextInput(&p.Title).Required().MaxLength(255).Autofocus(),
							form.NewTextarea(&p.Excerpt).
								Rows(3).
								Autosize().
								MaxLength(500).
								RequiredIf(&p.Stage, models.StageReady).
								HelperText("Required before the post is ready").
								BelowContent(form.NewCharacterCountSlot()).
								ColumnSpanFull(),
							contentEditor(p).HiddenOn(schema.OperationEdit),
							contentEditor(p).HiddenOn(schema.OperationCreate).
								DisabledWhen(form.Field(&p.Stage).Eq(models.StageReady)).
								Hint("Locked while the post is Ready"),
							// Covers are licensed: the local disk is private, and the
							// previews use signed URLs that expire. The website's cover
							// slot is 16:9 and 640 pixels wide.
							form.NewFileUpload(&p.Cover).
								Image().
								Disk("local").
								Directory("covers").
								AcceptedFileTypes("image/jpeg", "image/png", "image/webp").
								MaxSize(2048).
								ImageAspectRatio(form.AspectRatio{Width: 16, Height: 9}).
								ImageDimensions(form.ImageDimensions{MinWidth: 640}).
								ColumnSpanFull(),
							form.NewCheckbox(&p.CoverLicensed).
								Label("Licensed cover").
								HelperText("The magazine holds the rights to this cover").
								Accepted().
								VisibleWhen(form.Field(&p.Cover).Filled()),
						),
						form.NewSection("Details").Columns(2).Schema(
							form.NewSelect(&p.UserID).Relationship(&p.User, &p.User.Name).Label("Author").HiddenOn(schema.OperationCreate).ReadOnly(),
							// An editor tags a post with a topic the magazine
							// hasn't covered yet without leaving it.
							form.NewBelongsToManySelect(&p.Tags, func(t *models.Tag) *string { return &t.Name }).Label("Tags").CreateOptionForm(),
							// An editor files a contributor's post: they see its
							// category but list none to choose.
							form.NewSelect(&p.CategoryID).Relationship(&p.Category, &p.Category.Name).Label("Category").EditableFor(policies.ViewAnyCategories),
							form.NewSelect(&p.SubcategoryID).Label("Subcategory").OptionsFunc(subcategories, &p.CategoryID).EditableFor(policies.ViewAnyCategories),
							// Writers see the reviewer an editor chose but can't
							// change it. Only verified staff review, found by name
							// or email, and the editor tells them apart by their
							// portraits.
							form.NewSelect(&p.ReviewerID).Relationship(&p.Reviewer, &p.Reviewer.Name).
								Label("Reviewer").
								EditableFor(policies.AssignReviewer).
								Scope(func(query *model.Builder[models.User]) *model.Builder[models.User] {
									return query.WhereNotNull("email_verified_at")
								}).
								SearchableColumns(func(u *models.User) []any { return []any{&u.Name, &u.Email} }).
								OptionLabelFunc(func(_ context.Context, reviewer *models.User) string {
									return reviewer.Name + " (" + reviewer.Email + ")"
								}).
								OptionImageFunc(func(reviewer *models.User) string {
									if url := avatar(reviewer); url != nil {
										return *url
									}
									return ""
								}).
								VisibleWhen(form.Field(&p.Stage).IsIn(models.StageInReview, models.StageReady)),
							form.NewTextInput(&p.ReadingTime).MinValue(1).MaxValue(600).Suffix("min"),
							// Đồng, read and grouped as the staff member's
							// language writes them.
							form.NewTextInput(&p.Fee).
								Money("VND").
								MinValue(0).
								VisibleFor(policies.ViewFee),
							form.NewGrid().ResponsiveColumns(schema.NewResponsive(2)).ColumnSpanFull().Schema(
								entries.NewTextEntry(&p.CreatedAt).Label("Created").DateTime().HiddenOn(schema.OperationCreate),
								entries.NewComputedTextEntry("word_count", words).Label("Words").HiddenOn(schema.OperationCreate),
							),
						),
					),
					form.NewGroup().WithoutGrow().Schema(
						form.NewSection("Publishing").
							Icon(schema.IconSend).
							Collapsible().
							HeaderActions(action.NewFormAction(PublishNow{})).
							Schema(
								// Two to a line in the aside, in the order that a
								// post goes through them.
								form.NewToggleButtons(&p.Stage).
									EnumOptions(workflow...).
									EnumColors(workflow...).
									EnumIcons(workflow...).
									Default(models.StageDraft).
									ResponsiveColumns(schema.NewResponsive(2)),
								form.NewCheckbox(&p.Published).
									EditableFor(policies.PublishPosts),
								form.NewDateTimePicker(&p.PublishedAt).
									MinDate(date.Date{Year: 2019, Month: time.April, Day: 1}).
									VisibleWhen(form.Field(&p.Published).IsTrue()).
									EditableFor(policies.PublishPosts),
								form.NewDatePicker(&p.ExpiresOn).HelperText("Last day on the website"),
								form.NewRadio(&p.Visibility).
									EnumOptions(models.VisibilityPublic, models.VisibilityMembers, models.VisibilityPrivate).
									Descriptions(descriptionsOf([]models.Visibility{models.VisibilityPublic, models.VisibilityMembers, models.VisibilityPrivate}, models.Visibility.Description)).
									Cards().
									EnumIcons(models.VisibilityPublic, models.VisibilityMembers, models.VisibilityPrivate).
									Default(models.VisibilityPublic),
								form.NewCheckbox(&p.CommentsEnabled).Default(true).Label("Comments"),
								form.NewCheckbox(&p.Featured).
									HelperText("Shown at the top of the home page").
									VisibleFor(policies.FeaturePosts),
							),
						form.NewSection("Search engines").
							Icon(schema.IconSearch).
							Collapsed().
							Schema(
								form.NewTextInput(&p.SEOTitle).
									Label("SEO title").
									DeriveFrom(&p.Title, schema.DeriveTransformCopy).
									MaxLength(255).
									HelperText("Created from the title"),
								form.NewTextInput(&p.CanonicalURL).
									Label("Canonical URL").
									URL().
									Disabled().
									Hint(form.Markdown("Set on **import**")).
									HintColor(schema.ColorInfo).
									HintIcon(schema.IconLock).
									HintIconTooltip("An imported post points search engines at the address where it first ran"),
							),
					),
				),
			).TableOfContents().
				// The edit page has it as an action, which asks first.
				SaveButtons(form.NewSaveButton("submit-for-review").
					Label("Submit for review").
					Set(&p.Stage, models.StageInReview).
					HiddenOn(schema.OperationEdit).
					VisibleWhen(form.Field(&p.Stage).Eq(models.StageDraft)))
		}).
		Infolist(postInfolist).
		// The editors' queues sit in tabs above the list, and an empty list
		// offers to pull the syndication partners' feed.
		Table(func(p *models.Post) *table.Table {
			return postsTable(p).Tabs(
				table.NewTab("all").Label("All").Icon(schema.IconList).BadgeCount(),
				// The editors' queue: posts in review that no editor took on
				// yet.
				table.NewTab("needs_review").Label("No reviewer").Icon(schema.IconScanEye).
					Filter(&p.Stage, models.StageInReview).
					Constraint(&p.ReviewerID, table.IsNull()).
					BadgeCount().
					BadgeColor(schema.ColorWarning).
					VisibleFor(policies.AssignReviewer),
				table.NewTab("scheduled").Label("Scheduled").Icon(schema.IconClock).Scope(scheduled).BadgeCount(),
			).EmptyStateAction[SyncPartnerFeed]()
		}).
		// An editor publishes a post from its row, features it on the home
		// page or hands it over from the menu's Editorial section, and opens
		// the original of a syndicated one.
		RecordActions(
			publish(posts),
			action.NewRecordAction(SubmitForReview{}),
			action.NewActionGroup(
				action.NewActionGroup(
					action.NewRecordAction(Feature{}),
					action.NewRecordAction(ChangeAuthor{posts: posts}),
					action.NewRecordAction(CopyCategoryToSelected{}),
				).Label("Editorial"),
				openOriginal(),
				action.NewEditAction(),
				action.NewDeleteAction(),
			),
		).
		// The list as a spreadsheet, for the editors' weekly planning and
		// the syndication partners, who pick its columns in the export's
		// dialog, with each syndicated post's original URL and its tags.
		Export(func(p *models.Post) *export.Exporter {
			return export.New(
				export.NewColumn(&p.CanonicalURL).Label("Original URL"),
				export.NewRelationshipColumn(&p.Tags, func(t *models.Tag) *string { return &t.Name }).Label("Tags").Separator("; "),
			)
		}).
		// The partners' syndicated articles, from the spreadsheet their feeds
		// export: each is filed by its original URL, so that importing the
		// same feed again updates the articles rather than filing them
		// twice. A partner's section that the magazine lacks files the
		// article under News, and the partners write the day their licence
		// ends day first.
		Import(func(p *models.Post) *imports.Importer {
			return imports.New(
				imports.NewColumn(&p.Title).RequiredMapping().Example("Async traits land"),
				imports.NewColumn(&p.CanonicalURL).Label("Original URL").Guess("Original URL").RequiredMapping().Example("https://partner.example/async-traits"),
				imports.NewColumn(&p.Excerpt).Example("What changes for libraries"),
				imports.NewColumn(&p.Category.Name).Label("Category").Guess("Category").Fallback("News").Example("Rust"),
				imports.NewBelongsToManyColumn(&p.Tags, func(t *models.Tag) *string { return &t.Name }).Label("Tags").Guess("Tags").Separator(";").IgnoreBlankState().Example("async; traits"),
				imports.NewColumn(&p.ExpiresOn).Label("Licence ends").Guess("Licence ends").CastFunc(dayFirst).Example("31/12/2026"),
			).ResolveRecord(&p.CanonicalURL)
		}).
		// The export sits with the selection's actions, as it exports what
		// the list above it selects.
		ToolbarActions(action.NewExportAction(), action.NewBulkAction(PublishSelected{}), action.NewDeleteBulkAction()).
		// The partners' articles come in from above the list, by their feed
		// or by their spreadsheet, beside the way to the tags.
		IndexHeaderActions(action.NewResourceAction(SyncPartnerFeed{}), action.NewImportAction(), allTags(tags)).
		// The editor publishes, hands over and opens the original of the post
		// they're reading or editing, as from its row, and previews it as the
		// website will show it.
		EditHeaderActions(
			publish(posts),
			action.NewRecordAction(ChangeAuthor{posts: posts}),
			openOriginal(),
			previewPost(),
			action.NewDeleteAction(),
		).
		ViewHeaderActions(
			publish(posts),
			action.NewRecordAction(ChangeAuthor{posts: posts}),
			openOriginal(),
			previewPost(),
			action.NewRecordAction(SharePreview{}),
			addComment(comments),
		).
		RecordSubNavigation(postPages()).
		// The newsletter's issues that lead with the post, under its form and
		// its article.
		RelationManagers(PostIssues())
}

// The posts' list, which the archive shows without the tabs and the feed of
// the whole shelf.
func postsTable(p *models.Post) *table.Table {
	return table.New(
		table.NewTextColumn(&p.ID).Label("ID").Sortable().ToggleableHiddenByDefault(),
		table.NewTextColumn(&p.Title).Description(&p.Excerpt).Weight(schema.FontWeightSemibold).IconFunc(pinned).Sortable().Searchable().CardTitle(),
		table.NewTextColumn(&p.Slug).FontFamily(schema.FontFamilyMono).Size(schema.TextSizeXS).ToggleableHiddenByDefault(),
		table.NewTextColumn(&p.Stage).Badge().EnumLabels(workflow...).EnumColors(workflow...).EnumIcons(workflow...).
			Toggleable().CardBadge(),
		table.NewTextColumn(&p.User.Name).Label("Author").Avatar().URLToRelated().Sortable().Searchable().CardMeta(),
		table.NewSelectColumn(&p.CategoryID).Relationship(&p.Category, &p.Category.Name).Label("Category").Placeholder("Uncategorized").SearchableOptions().
			ColorFunc(func(post *models.Post) schema.Color { return post.Category.Swatch() }).VisibleFor(policies.ViewAnyCategories).CardMeta(),
	).ColumnGroup(table.NewColumnGroup("Publishing",
		table.NewIconColumn(&p.Published).Boolean().Alignment(schema.AlignmentCenter),
		table.NewTextColumn(&p.PublishedAt).DateTime().SinceTooltip().Sortable().CardMeta(),
		table.NewTextColumn(&p.ExpiresOn).Date().ToggleableHiddenByDefault(),
		table.NewToggleColumn(&p.Featured).OnIcon(schema.IconPin).OffIcon(schema.IconPinOff).VisibleFor(policies.FeaturePosts).ToggleableHiddenByDefault(),
	)).Columns(
		table.NewTextInputColumn(&p.ReadingTime).Suffix("min").VisibleFrom(schema.ContainerSize3XL).ToggleableHiddenByDefault(),
		table.NewTextColumn(&p.SubmittedAt).Label("Submitted").Since().Sortable().ToggleableHiddenByDefault(),
		table.NewTextColumn(&p.Fee).Money("VND").Default(0).Summarize(table.NewSum().Label("Fees")).VisibleFor(policies.ViewFee).ToggleableHiddenByDefault(),
		table.NewCountTextColumn(&p.Comments).Label("Comments").Numeric(0),
		// A post that draws abuse closes its comments from the list.
		table.NewCheckboxColumn(&p.CommentsEnabled).Label("Comments open").ToggleableHiddenByDefault(),
		// Covers are landscape, as the website crops them.
		table.NewImageColumn(&p.Cover).Alt("Cover").Disk("local").ImageWidth(48).ImageHeight(32).ToggleableHiddenByDefault(),
		table.NewTextColumn(&p.CreatedAt).DateTime().Label("Created").Sortable().ToggleableHiddenByDefault(),
	).Filters(
		table.NewTernaryFilter(&p.Published),
		table.NewTernaryFilter(&p.Cover).Placeholder("With or without a cover").
			TrueLabel("With a cover").FalseLabel("Without a cover"),
		table.NewSelectFilter(&p.Stage).EnumOptions(workflow...).Multiple().Placeholder("Any stage").Promoted(),
		// Only writers sign posts, and the desk tells the freelancers
		// from the staff writers.
		table.NewRelationshipSelectFilter(&p.User, &p.User.Name).Label("Author").
			Scope(func(query *model.Builder[models.User]) *model.Builder[models.User] {
				return query.WhereIn("role", []models.Role{models.RoleAuthor, models.RoleContributor})
			}).
			OptionLabelFunc(func(ctx context.Context, writer *models.User) string {
				if writer.Role == models.RoleContributor {
					return lang.Get(ctx, ":name (freelance)", "name", writer.Name)
				}
				return writer.Name
			}),
		table.NewRelationshipSelectFilter(&p.Category, &p.Category.Name).Label("Category").
			Preload().EmptyOption().EmptyOptionLabel("Uncategorized"),
		// A moderator writes none.
		table.NewQueryFilter("mine").Label("My posts").Toggle().Promoted().VisibleFor(policies.CreatePost).QueryFunc(mine),
		// The desk finds the posts that have waited in review since
		// before a day.
		table.NewDateFilter(&p.SubmittedAt).Label("Submitted for review"),
		table.NewQueryTernaryFilter("has_comments").Label("Has comments").QueryFunc(hasComments),
		readingTimeFilter(),
		// Only verified staff review, found by name or email, as the
		// post's form offers them.
		table.NewFormQueryFilter("review", func(i *ReviewWait) *form.Form {
			return form.New(
				form.NewSelect(&i.ReviewerID).Relationship(&i.Reviewer, &i.Reviewer.Name).Label("Reviewer").
					// Moderators have no staff list to choose from.
					VisibleFor(policies.ViewAnyStaff).
					Scope(func(query *model.Builder[models.User]) *model.Builder[models.User] {
						return query.WhereNotNull("email_verified_at")
					}).
					SearchableColumns(func(u *models.User) []any { return []any{&u.Name, &u.Email} }).
					ColumnSpan(1),
				form.NewTextInput(&i.Days).Label("For at least").Integer().MinValue(1).MaxValue(365).Suffix("days").ColumnSpan(1),
			).ResponsiveColumns(schema.NewResponsive(2))
		}).
			Label("Waiting for review").
			QueryFunc(reviewWait),
	).
		// The editors' weekly plan: every stage's posts together, in
		// the workflow's order, or every section's, when the desk plans
		// the website's front pages: it opens the ones it works on.
		Groups(
			table.NewGroup(&p.Stage).EnumLabels(workflow...).Collapsible(),
			table.NewGroup(&p.Category.Name).Label("Section").Collapsed(),
		).
		// The desk's planning meeting moves the posts from an idea to
		// ready, and a writer hands their own draft to it.
		Board(table.NewBoard(&p.Stage).
			Columns(workflow...).
			EnumColors(workflow...).
			EnumIcons(workflow...).
			CanMoveFunc(mayMove)).
		DefaultSortBy(
			table.NewSort(&p.Stage, table.SortDirectionAsc),
			table.NewSort(&p.PublishedAt, table.SortDirectionDesc),
		).
		// An editor finds a post by a phrase of its text, its writer,
		// its URL or its ID, the most relevant first, or by the subject
		// of a newsletter issue that led with it.
		SearchPlaceholder("Search text, author, slug or ID").
		Searchable(&p.ID, &p.Slug, &p.Excerpt, &p.Content, table.NewRelatedSearch(&p.Issues, func(i *models.Issue) *string { return &i.Subject })).
		SearchMode(schema.SearchModeFullText).
		SearchLanguage("english_unaccent").
		SearchVector().
		// Editors combine several of the filters at once, in a modal
		// wide enough for them: the six choices three to a row, and the
		// others two to a row below, where the two forms have the room
		// for their fields. A phone stacks them.
		FiltersLayout(schema.FiltersLayoutModal).
		FiltersFormWidth(schema.Width4XL).
		FiltersFormSchema(
			table.NewResponsiveFiltersGrid(schema.Responsive[int]{Default: new(1), At: map[schema.ContainerSize]int{
				schema.ContainerSizeSM: 2, schema.ContainerSize3XL: 3, schema.ContainerSize6XL: 6,
			}}).Filters("published", "cover", "stage", "user", "category", "mine"),
			table.NewResponsiveFiltersGrid(schema.Responsive[int]{Default: new(1), At: map[schema.ContainerSize]int{
				schema.ContainerSize3XL: 2,
			}}).Filters("submitted_at", "has_comments", "reading_time", "review"),
		).
		Selectable().
		// Board members read the list, and nothing on it writes for
		// them.
		ReadOnlyFor(policies.ReadPostsOnly)
}

// As 31/12/2026.
func dayFirst(cell string) string {
	parts := strings.Split(cell, "/")
	if len(parts) != 3 {
		return cell
	}

	return fmt.Sprintf("%s-%02s-%02s", parts[2], parts[1], parts[0])
}

// Readers see the save of a live post at once, so its toast links to the View page.
func savedPost(ctx context.Context, posts *Resource[models.Post], post *models.Post) *halogen.Notification {
	body := post.Title
	if post.Published {
		body = lang.Get(ctx, ":title is live: readers see this version now", "title", post.Title)
	}
	toast := halogen.NewNotification(lang.Get(ctx, "Post saved")).Status(schema.StatusSuccess).Body(body)
	if view, err := posts.ViewURL(ctx, post); err == nil {
		toast.Actions(halogen.NewNotificationAction("View").Label(lang.Get(ctx, "View")).URL(view))
	}

	return toast
}

// A post published without a date goes out at once.
func publishNow(data *form.FormData[models.Post]) {
	post := data.Record()
	published, _ := data.Get(&post.Published)
	at, dated := data.Get(&post.PublishedAt)
	if published && dated && at == nil {
		data.Set(&post.PublishedAt, new(time.Now()))
	}
}

func mine(_ context.Context, query *model.Builder[models.Post], user *models.User) (*model.Builder[models.Post], error) {
	return query.WhereEq("user_id", user.ID), nil
}

// Without the comments in the trash.
func hasComments(_ context.Context, query *model.Builder[models.Post], _ *models.User, answered bool) (*model.Builder[models.Post], error) {
	kept := func(comments *model.Builder[models.Comment]) *model.Builder[models.Comment] {
		return comments.WhereNull("deleted_at")
	}
	if answered {
		return query.HasWhere("comments", kept), nil
	}

	return query.DoesntHaveWhere("comments", kept), nil
}

// ReadingTime is the reading time filter's input: the posts that read in
// at least Min and at most Max minutes.
type ReadingTime struct {
	Min *int32 `json:"min"`
	Max *int32 `json:"max"`
}

// readingTimeFilter is the "Reading time" filter, which a writer's posts have
// too.
func readingTimeFilter() *table.FormQueryFilter[ReadingTime] {
	// Two narrow number fields fit side by side at every width, a
	// filter's column included.
	return table.NewFormQueryFilter("reading_time", func(i *ReadingTime) *form.Form {
		return form.New(
			form.NewTextInput(&i.Min).Label("From").Integer().MinValue(1).Suffix("min").ColumnSpan(1),
			form.NewTextInput(&i.Max).Label("To").Integer().MinValue(1).Suffix("min").ColumnSpan(1),
		).ResponsiveColumns(schema.NewResponsive(2))
	}).
		Label("Reading time").
		QueryFunc(readingTime).
		IndicatorsFunc(readingTimeChips)
}

func readingTime(_ context.Context, query *model.Builder[models.Post], _ *models.User, input *ReadingTime) (*model.Builder[models.Post], error) {
	if input.Min != nil {
		query = query.WhereGe("reading_time", *input.Min)
	}
	if input.Max != nil {
		query = query.WhereLe("reading_time", *input.Max)
	}

	return query, nil
}

func readingTimeChips(ctx context.Context, input *ReadingTime) []*table.Indicator {
	var chips []*table.Indicator
	if input.Min != nil {
		reads := lang.Get(ctx, "Reads in :minutes min or more", "minutes", *input.Min)
		chips = append(chips, table.NewIndicator(reads).Removing(&input.Min))
	}
	if input.Max != nil {
		reads := lang.Get(ctx, "Reads in :minutes min or less", "minutes", *input.Max)
		chips = append(chips, table.NewIndicator(reads).Removing(&input.Max))
	}

	return chips
}

// ReviewWait is the review filter's input: the posts that have waited for
// Reviewer for at least Days days, by which the desk finds what to remind a
// reviewer of or to hand to another.
type ReviewWait struct {
	ReviewerID *int64       `json:"reviewer_id"`
	Reviewer   *models.User `json:"reviewer,omitzero" model:"belongs_to"`
	Days       *int32       `json:"days"`
}

func reviewWait(_ context.Context, query *model.Builder[models.Post], _ *models.User, input *ReviewWait) (*model.Builder[models.Post], error) {
	query = query.WhereEq("stage", models.StageInReview)
	if input.ReviewerID != nil {
		query = query.WhereEq("reviewer_id", *input.ReviewerID)
	}
	if input.Days != nil {
		query = query.WhereLe("submitted_at", time.Now().AddDate(0, 0, -int(*input.Days)))
	}

	return query, nil
}

func scheduled(query *model.Builder[models.Post]) *model.Builder[models.Post] {
	return query.WhereGt("published_at", time.Now())
}

// PublishInput is when readers see a post that Publish publishes.
type PublishInput struct {
	// PublishedAt is now, unless set.
	PublishedAt *time.Time `json:"published_at"`
}

// Publish publishes a post, at once or at the time its modal sets, from the
// posts list and from the post's pages, where its modal offers to schedule
// the post instead (SchedulePost), and from a writer's posts on their staff
// record. When an editor publishes another writer's post, its author finds
// it in their notifications, and sees it as a toast in the panel if they
// have it open. An editor publishes the post they reviewed: the run carries
// the post's version as the page showed it, and a post that its writer
// changed since is refused with "The post changed since you opened it",
// publishing nothing.
type Publish struct {
	// The toast and the author's notification open its pages.
	posts *Resource[models.Post]
}

// Definition shows the action on the posts that aren't published yet.
func (Publish) Definition(d *action.Definition[models.Post, PublishInput]) *action.Definition[models.Post, PublishInput] {
	return d.Label("Publish").PastLabel("Published").
		Color(schema.ColorSuccess).
		RequiresConfirmation().
		// Alt and Shift with P, which a field's typing never presses.
		KeyBindings(action.NewKeyBinding(action.KeyP).Alt().Shift()).
		Schema(func(in *PublishInput) []form.Component {
			return []form.Component{
				form.NewDateTimePicker(&in.PublishedAt).
					Label("Publish at").
					MinDate(date.Date{Year: 2019, Month: time.April, Day: 1}).
					HelperText("Leave empty to use the current time"),
			}
		}).
		VisibleFunc(func(post *models.Post) bool { return !post.Published }).
		RequiresVersion()
}

// Authorize lets an editor publish any post, and an author their own.
func (Publish) Authorize(ctx context.Context, user *models.User, post *models.Post) error {
	return policies.PublishPost(post)(ctx, user)
}

// Handle publishes post, with a toast that stays until the user closes it or
// follows its link to the post. The publish counts as a save, so an edit
// form opened before it is stale. The author's notification is stored in the
// action's transaction, so a publish that rolls back notifies nobody, and
// shows at once as a toast in each page of the panel that they have open.
func (p Publish) Handle(ctx context.Context, post *models.Post, user *models.User, input PublishInput) (*action.Result, error) {
	publishedAt := date.Now(ctx).UTC()
	if input.PublishedAt != nil {
		publishedAt = *input.PublishedAt
	}
	values := db.Values{"stage": models.StageReady, "published": true, "published_at": publishedAt, "lock_version": nextVersion}
	if err := model.Update(ctx, post, values); err != nil {
		return nil, err
	}
	if post.UserID != user.ID {
		author, err := model.Find[models.User](ctx, post.UserID)
		if err != nil {
			return nil, err
		}
		published, err := openThePost(ctx, p.posts, halogen.NewNotification("Published"), post)
		if err != nil {
			return nil, err
		}
		published.Status(schema.StatusSuccess).Icon(schema.IconSend)
		if err := published.SendToDatabase(ctx, author); err != nil {
			return nil, err
		}
		if err := published.Broadcast(ctx, author); err != nil {
			return nil, err
		}
	}
	view, err := p.posts.ViewURL(ctx, post)
	if err != nil {
		return nil, err
	}

	return action.Notify(halogen.NewNotification(lang.Get(ctx, "Published")).
		Status(schema.StatusSuccess).
		Body(post.Title).
		Persistent().
		Actions(halogen.NewNotificationAction(lang.Get(ctx, "View post")).URL(view))), nil
}

// The link marks the notification read.
func openThePost(ctx context.Context, posts *Resource[models.Post], notification *halogen.Notification, post *models.Post) (*halogen.Notification, error) {
	edit, err := posts.EditURL(ctx, post)
	if err != nil {
		return nil, err
	}

	return notification.
		Body(post.Title).
		Status(schema.StatusInfo).
		Icon(schema.IconNewspaper).
		Actions(halogen.NewNotificationAction("Open the post").Label("Open the post").URL(edit).MarkAsRead()), nil
}

func publish(posts *Resource[models.Post]) *action.RecordAction[models.Post, models.User, PublishInput] {
	return action.NewRecordAction(Publish{posts: posts}).ExtraFooterAction(SchedulePost{})
}

// SchedulePostInput is when a post that SchedulePost schedules goes out.
type SchedulePostInput struct {
	// PublishOn is to come.
	PublishOn *time.Time `json:"publish_on"`
}

// SchedulePost plans a post into the editorial calendar at a time to come,
// ready to go out, without publishing it yet: "Schedule instead" in
// Publish's modal, which opens on the time that Publish's modal holds.
type SchedulePost struct{}

// Definition asks for a time to come.
func (SchedulePost) Definition(d *action.Definition[models.Post, SchedulePostInput]) *action.Definition[models.Post, SchedulePostInput] {
	return d.Label("Schedule instead").PastLabel("Scheduled").
		Schema(func(in *SchedulePostInput) []form.Component {
			return []form.Component{
				form.NewDateTimePicker(&in.PublishOn).
					Required().
					AfterDate(form.RelativeDateNow),
			}
		}).
		ModalHeading("Schedule the post").
		ModalSubmitActionLabel("Schedule post").
		ModalIcon(schema.IconCalendarClock)
}

// Authorize lets an editor schedule any post, and an author their own.
func (SchedulePost) Authorize(ctx context.Context, user *models.User, post *models.Post) error {
	return policies.PublishPost(post)(ctx, user)
}

// Handle makes post ready to go out at the time the modal set.
func (SchedulePost) Handle(ctx context.Context, post *models.Post, _ *models.User, input SchedulePostInput) (*action.Result, error) {
	values := db.Values{"stage": models.StageReady, "published_at": *input.PublishOn, "lock_version": nextVersion}
	if err := model.Update(ctx, post, values); err != nil {
		return nil, err
	}

	return action.Success(lang.Get(ctx, "Scheduled")), nil
}

// Fill starts the modal from the time that Publish's modal holds.
func (SchedulePost) Fill(_ *models.Post, _ *models.User, publish PublishInput) SchedulePostInput {
	return SchedulePostInput{PublishOn: publish.PublishedAt}
}

// PublishSelected publishes the selected posts at once, at most ten times a
// minute, as the editor saw them in the list. A post that is already
// published, or that the user may not publish, is rejected, and so is one
// that its review hasn't made ready and one that its writer changed since
// the editor selected it.
type PublishSelected struct{}

// Definition asks the editor to confirm, and clears the selection after.
func (PublishSelected) Definition(d *action.Definition[models.Post, struct{}]) *action.Definition[models.Post, struct{}] {
	return d.Label("Publish").PastLabel("Published").
		RequiresConfirmation().
		ModalDescription("Only posts that are ready are published").
		DeselectRecordsAfterCompletion().
		RateLimit(rate.PerMinute(10)).
		VisibleFunc(func(post *models.Post) bool { return !post.Published }).
		RequiresVersion()
}

// Authorize lets an editor publish any post, and an author their own.
func (PublishSelected) Authorize(ctx context.Context, user *models.User, post *models.Post) error {
	return policies.PublishPost(post)(ctx, user)
}

// Handle publishes post, once its review made it ready, as a save.
func (PublishSelected) Handle(ctx context.Context, post *models.Post, _ *models.User, _ struct{}) error {
	if post.Stage != models.StageReady {
		return action.Skip(lang.Get(ctx, "not ready"))
	}

	return model.Update(ctx, post, db.Values{"published": true, "published_at": date.Now(ctx).UTC(), "lock_version": nextVersion})
}

// In the write's own statement.
var nextVersion = db.Raw("lock_version + 1")

// PublishNow turns a post's Published switch on and dates it now, from the
// header of its Publishing section, so that a writer done with a post
// needn't set both fields by hand. The save publishes it.
type PublishNow struct{}

// Definition labels the action, a button beside the section's heading.
func (PublishNow) Definition(d *action.Definition[models.Post, struct{}]) *action.Definition[models.Post, struct{}] {
	return d.Label("Publish now").PastLabel("Published")
}

// Authorize lets the staff who publish posts run it.
func (PublishNow) Authorize(ctx context.Context, user *models.User, _ *models.Post) error {
	return policies.PublishPosts()(ctx, user)
}

// Handle sets the form's Published and its date.
func (PublishNow) Handle(ctx context.Context, state *form.State, p *models.Post, _ *models.User, _ struct{}) (*action.Result, error) {
	state.Set(&p.Published, true)
	state.Set(&p.PublishedAt, new(date.Now(ctx).UTC()))

	return action.None(), nil
}

// PostTags is a post's tags, which its edit page attaches, picked by handle
// or name, creates and detaches, one by one or several at once when a post
// is retagged, keeping the tags themselves. A tag typed here that the title
// has already is that tag, which the post takes, where the Tags list
// refuses it as taken.
func PostTags() *halogen.RelationManager[models.Post, models.Tag, models.User] {
	return panels.NewRelationManager(func(p *models.Post) *[]models.Tag { return &p.Tags }).
		Title("Tags").
		Icon(schema.IconTags).
		RecordTitleAttribute(func(t *models.Tag) *string { return &t.Name }).
		Form(func(t *models.Tag) *form.Form {
			return form.New(
				form.NewTextInput(&t.Name).Required().MaxLength(255),
				form.NewTextInput(&t.Handle).StripCharacters(" ", "-").Required().MaxLength(255).AlphaNum(),
			)
		}).
		Table(func(t *models.Tag) *table.Table {
			return table.New(
				table.NewTextColumn(&t.Name).Sortable().Searchable(),
				table.NewTextColumn(&t.Handle).Prefix("#"),
			)
		}).
		HeaderActions(
			action.NewCreateAction().CreateFunc(reuseTag),
			// Editors know a tag by its handle as often as by its name.
			action.NewAttachAction().Preload().SearchColumns(func(t *models.Tag) []any { return []any{&t.Handle, &t.Name} }),
		).
		RecordActions(action.NewEditAction(), action.NewDetachAction()).
		ToolbarActions(action.NewDetachBulkAction())
}

// allTags opens the tags' list, where an editor deletes a tag and reads how
// many posts carry it.
func allTags(tags *Resource[models.Tag]) *action.ResourceURLAction {
	return action.NewResourceURLAction("Tags").Label("Tags").
		URLFunc(func(ctx context.Context, _ *models.User) (string, error) {
			return widgets.NewListURL(tags).URL(ctx)
		}).
		VisibleFor(policies.ViewAnyTags)
}

// The post takes the title's own tag of the handle or the name rather than a second one.
func reuseTag(ctx context.Context, tag *models.Tag) (*models.Tag, error) {
	tag.Handle = strings.ToLower(tag.Handle)
	for _, match := range [][2]string{{"handle", tag.Handle}, {"name", tag.Name}} {
		found, err := model.Query[models.Tag]().
			WhereEq("publication_id", tag.PublicationID).
			WhereEq(match[0], match[1]).
			First(ctx)
		if err == nil {
			return &found, nil
		}
		if !db.IsNotFound(err) {
			return nil, err
		}
	}

	return tag, model.Create(ctx, tag)
}

// The posts import gives a syndicated post its canonical URL.
func openOriginal() *action.URLAction[models.Post] {
	return action.NewURLAction[models.Post]("Open original").
		Label("Open original").
		Icon(schema.IconExternalLink).
		URLFunc(func(_ context.Context, post *models.Post) (string, error) {
			if post.CanonicalURL == nil {
				return "", nil
			}
			return *post.CanonicalURL, nil
		}).
		OpenURLInNewTab()
}

// The link works for a day.
func previewPost() *action.URLAction[models.Post] {
	return action.NewURLAction[models.Post]("Preview").
		Label("Preview").
		URLFunc(func(ctx context.Context, post *models.Post) (string, error) {
			return urls.TemporarySignedRoute(ctx, "posts.preview", 24*time.Hour, post.ID)
		}).
		OpenURLInNewTab()
}

// As when a reader sends their comment by email and a moderator files it.
func addComment(comments *Resource[models.Comment]) *action.URLAction[models.Post] {
	return action.NewURLAction[models.Post]("Add comment").
		Label("Add comment").
		URLFunc(func(ctx context.Context, post *models.Post) (string, error) {
			return comments.CreateURL(ctx, func(data *form.FormData[models.Comment]) {
				data.Set(&data.Record().PostID, post.ID)
			})
		}).
		VisibleFor(policies.CreateComment)
}

func uniqueSlug(ctx context.Context, post *models.Post) error {
	taken, err := model.Query[models.Post]().
		WhereEq("publication_id", post.PublicationID).
		WhereEq("slug", post.Slug).
		Where("id", "!=", post.ID).
		Exists(ctx)
	if err != nil || !taken {
		return err
	}

	return web.Errorf(http.StatusConflict, "%s", lang.Get(ctx, "Another post already has the address \":slug\". Choose another title.", "slug", post.Slug))
}

// Among the sections of the request's title.
func subcategories(ctx context.Context, parents []string) ([]schema.SelectOption, error) {
	title, ok := tenancy.Key[int64](ctx)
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
		options = append(options, schema.SelectOption{Value: strconv.FormatInt(child.ID, 10), Label: child.Name})
	}

	return options, nil
}

var workflow = []models.Stage{models.StagePitch, models.StageDraft, models.StageInReview, models.StageReady}

// An editor moves a post to any stage, once a ready one has the excerpt that
// the form asks for, and a writer their draft to review.
func mayMove(ctx context.Context, user *models.User, post *models.Post, _, to models.Stage) error {
	ready := to == models.StageReady
	switch {
	case user.Role.IsWriter() && ready:
		return auth.Deny(lang.Get(ctx, "The editors review a post before it's ready"))
	case user.Role.IsWriter():
		return SubmitForReview{}.Authorize(ctx, user, post)
	case ready && (post.Excerpt == nil || strings.TrimSpace(*post.Excerpt) == ""):
		return auth.Deny(lang.Get(ctx, "A ready post needs an excerpt"))
	}

	return nil
}

func pinned(p *models.Post) schema.Icon {
	if p.Featured {
		return schema.IconPin
	}

	return ""
}

// SyncPartnerFeed pulls the partners' feed into the posts: each new article
// becomes a draft of the editor's, filed by its original URL, and an article
// filed before takes the feed's title and teaser.
type SyncPartnerFeed struct{}

type feedArticle struct {
	Title string `json:"title"`
	// URL is where the article first ran, which files it: the post that
	// holds it is the syndicated post.
	URL     string  `json:"url"`
	Excerpt *string `json:"excerpt"`
}

// Definition asks the editor to confirm, and says what the sync does.
func (SyncPartnerFeed) Definition(d *action.Definition[struct{}, struct{}]) *action.Definition[struct{}, struct{}] {
	return d.Label("Sync partner feed").PastLabel("Synced the partner feed").
		RequiresConfirmation().
		ModalDescription("New articles become drafts. Existing titles and excerpts are overwritten.")
}

// Authorize lets the editors sync the feed.
func (SyncPartnerFeed) Authorize(ctx context.Context, user *models.User) error {
	return policies.SyncPartnerFeed()(ctx, user)
}

// Handle files the feed's articles under the title whose posts the editor
// syncs, the partner's syndication title. A filed article is locked as it's
// read, so that an editor's save waits for the sync's, and its save counts
// in its lock_version.
func (SyncPartnerFeed) Handle(ctx context.Context, user *models.User, _ struct{}) (*action.Result, error) {
	articles, err := httpclient.GetJSON[[]feedArticle](ctx, services.From(ctx).PartnerFeedURL)
	if err != nil {
		laravel.Report(ctx, err)
		return action.Danger(lang.Get(ctx, "The partners' feed doesn't answer. Try again later.")), nil
	}
	publication, _ := tenancy.Key[int64](ctx)
	var filed, updated int
	err = db.TransactionWithAttempts(ctx, 3, func(ctx context.Context) error {
		filed, updated = 0, 0
		for _, article := range articles {
			post, err := model.Query[models.Post]().
				WhereEq("publication_id", publication).
				WhereEq("canonical_url", article.URL).
				LockForUpdate().
				First(ctx)
			switch {
			case err == nil:
				values := db.Values{"title": article.Title, "excerpt": article.Excerpt, "lock_version": nextVersion}
				if err := model.Update(ctx, &post, values); err != nil {
					return err
				}
				updated++
			case db.IsNotFound(err):
				post := models.Post{PublicationID: publication, UserID: user.ID, Title: article.Title, Excerpt: article.Excerpt, CanonicalURL: &article.URL}
				if err := model.Create(ctx, &post); err != nil {
					return err
				}
				filed++
			default:
				return err
			}
		}
		return nil
	})
	if err != nil {
		return nil, err
	}

	return action.Success(lang.Get(ctx, "Synced the partner feed: :filed new, :updated updated", "filed", filed, "updated", updated)), nil
}

// MaxDrafts is how many unpublished posts a writer keeps at once, in /admin
// and in the contributors' portal.
const MaxDrafts = 20

// The editors' drafts are the magazine's own.
func capDrafts(ctx context.Context) error {
	user := auth.User[models.User](ctx)
	if !user.Role.IsWriter() {
		return nil
	}
	drafts, err := model.Query[models.Post]().WhereEq("user_id", user.ID).WhereEq("published", false).Count(ctx)
	if err != nil {
		return err
	}
	if drafts >= MaxDrafts {
		return web.Errorf(http.StatusConflict, "%s", lang.Get(ctx, "You have :count drafts. Publish or delete one before starting another.", "count", drafts))
	}

	return nil
}
