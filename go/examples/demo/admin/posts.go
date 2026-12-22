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
	"go.laravel.com/model"
	"go.laravel.com/rate"
	"go.laravel.com/urls"
	"go.laravel.com/validation/rule"
	"go.laravel.com/web"

	"halogenhq.dev/halogen"
	"halogenhq.dev/halogen/action"
	"halogenhq.dev/halogen/ai"
	"halogenhq.dev/halogen/api"
	"halogenhq.dev/halogen/entries"
	"halogenhq.dev/halogen/export"
	"halogenhq.dev/halogen/form"
	"halogenhq.dev/halogen/i18n"
	"halogenhq.dev/halogen/imports"
	"halogenhq.dev/halogen/schema"
	"halogenhq.dev/halogen/table"
	"halogenhq.dev/halogen/tenancy"
	"halogenhq.dev/halogen/widgets"

	"demo/admin/newsroom"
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
		ModelLabel(newsroom.Words.Label("posts.model")).
		PluralModelLabel(newsroom.Words.Label("posts.plural")).
		NavigationLabel(newsroom.Words.Label("posts.navigation")).
		TenantOwnershipRelationship(func(p *models.Post) *int64 { return &p.PublicationID }).
		// The list's many columns and the form's two use the whole window.
		MaxContentWidth(schema.WidthFull).
		QueryFunc(func(_ context.Context, query *model.Builder[models.Post], user *models.User) *model.Builder[models.Post] {
			if user.Role.IsWriter() {
				return query.Where("user_id", "=", user.ID)
			}
			return query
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
				WithoutFields(&p.Fee)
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
					form.NewSection(newsroom.Words.Label("posts.content")).Schema(
						form.NewSelect(&p.UserID).Relationship(&p.User, "name").Label(newsroom.Words.Label("posts.author")).HiddenOn(schema.OperationCreate).ReadOnly(),
						form.NewTextInput(&p.Title).Required().MaxLength(255).Autofocus(),
						form.NewGrid().Schema(
							form.NewToggleButtons(&p.Stage).
								EnumOptions(workflow...).
								Colors(stageColors()).
								Icons(stageIcons()).
								Default(models.StageDraft).
								Grouped(),
							// An editor tags a post with a topic the magazine
							// hasn't covered yet without leaving it.
							form.NewBelongsToManySelect(&p.Tags, "name").Label(newsroom.Words.Label("posts.tags")).CreateOptionForm(),
						),
						// An editor files a contributor's post: they see its
						// category but list none to choose.
						form.NewGrid().Schema(
							form.NewSelect(&p.CategoryID).Relationship(&p.Category, "name").Label(newsroom.Words.Label("posts.category")).EditableFor(policies.ViewAnyCategories),
							form.NewSelect(&p.SubcategoryID).Label(newsroom.Words.Label("posts.subcategory")).OptionsFunc(subcategories, &p.CategoryID).EditableFor(policies.ViewAnyCategories),
						),
						// Writers see the reviewer an editor chose but can't
						// change it. Only verified staff review, found by name
						// or email, and the editor tells them apart by their
						// portraits.
						form.NewSelect(&p.ReviewerID).Relationship(&p.Reviewer, "name").
							Label(newsroom.Words.Label("posts.reviewer")).
							EditableFor(policies.AssignReviewer).
							QueryFunc(func(_ context.Context, query *model.Builder[models.User], _ *models.User) *model.Builder[models.User] {
								return query.WhereNotNull("email_verified_at")
							}).
							SearchableColumns("name", "email").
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
						form.NewTextarea(&p.Excerpt).
							Rows(3).
							Autosize().
							MaxLength(500).
							RequiredIf(&p.Stage, models.StageReady).
							HelperText(newsroom.Words.Label("posts.excerpt_help")).
							BelowContent(form.NewCharacterCountSlot()).
							ColumnSpanFull(),
						contentEditor(p),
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
							Label(newsroom.Words.Label("posts.cover_licensed")).
							HelperText(newsroom.Words.Label("posts.cover_licensed_help")).
							Accepted().
							VisibleWhen(form.Field(&p.Cover).Filled()),
						form.NewTextInput(&p.ReadingTime).MinValue(1).MaxValue(600).Suffix(newsroom.Words.Label("posts.minutes")),
						// Đồng, read and grouped as the staff member's
						// language writes them.
						form.NewTextInput(&p.Fee).
							Money("VND").
							MinValue(0).
							HelperText(newsroom.Words.Label("posts.fee_help")).
							VisibleFor(policies.ViewFee),
						entries.NewTextEntry(&p.CreatedAt).Label(newsroom.Words.Label("posts.created")).DateTime().HiddenOn(schema.OperationCreate),
						entries.NewComputedTextEntry("word_count", words).Label(newsroom.Words.Label("posts.words")).HiddenOn(schema.OperationCreate),
					),
					form.NewGroup().WithoutGrow().Schema(
						form.NewSection(newsroom.Words.Label("posts.publishing")).
							Description(newsroom.Words.Label("posts.publishing_description")).
							Icon(schema.IconSend).
							Compact().
							Collapsible().
							HeaderActions(action.NewFormAction(PublishNow{})).
							Schema(
								form.NewToggle(&p.Published).
									OnIcon(schema.IconEye).
									OffIcon(schema.IconEyeOff).
									OnColor(schema.ColorSuccess).
									EditableFor(policies.PublishPosts),
								form.NewDateTimePicker(&p.PublishedAt).
									MinDate(date.Date{Year: 2019, Month: time.April, Day: 1}).
									VisibleWhen(form.Field(&p.Published).IsTrue()).
									EditableFor(policies.PublishPosts),
								form.NewDatePicker(&p.ExpiresOn).HelperText(newsroom.Words.Label("posts.expires_on_help")),
								form.NewRadio(&p.Visibility).
									EnumOptions(models.VisibilityPublic, models.VisibilityMembers, models.VisibilityPrivate).
									Descriptions(visibilityDescriptions()).
									Default(models.VisibilityPublic).
									Inline(),
								form.NewRadio(&p.CommentsEnabled).Boolean().Default(true).Label(newsroom.Words.Label("posts.comments")),
								form.NewCheckbox(&p.Featured).
									HelperText(newsroom.Words.Label("posts.featured_help")).
									VisibleFor(policies.FeaturePosts),
							),
						form.NewSection(newsroom.Words.Label("posts.search_engines")).
							Icon(schema.IconSearch).
							Compact().
							Collapsed().
							Schema(
								form.NewTextInput(&p.SEOTitle).
									Label(newsroom.Words.Label("posts.seo_title")).
									DeriveFrom(&p.Title, schema.DeriveTransformCopy).
									MaxLength(255).
									HelperText(newsroom.Words.Label("posts.seo_title_help")),
								form.NewTextInput(&p.CanonicalURL).
									Label(newsroom.Words.Label("posts.canonical_url")).
									URL().
									Disabled().
									Hint(form.Markdown(newsroom.Words.Label("posts.canonical_url_hint"))).
									HintColor(schema.ColorInfo).
									HintIcon(schema.IconLock).
									HintIconTooltip(newsroom.Words.Label("posts.canonical_url_tooltip")),
							),
					),
				),
			).TableOfContents()
		}).
		Infolist(postInfolist).
		// The editors' queues sit in tabs above the list, and an empty list
		// offers to pull the syndication partners' feed.
		Table(func(p *models.Post) *table.Table {
			return postsTable(p).Tabs(
				table.NewTab("all").Label(newsroom.Words.Label("posts.tab_all")).Icon(schema.IconList),
				// The editors' queue: posts in review that no editor took on
				// yet.
				table.NewTab("needs_review").Label(newsroom.Words.Label("posts.tab_needs_review")).Icon(schema.IconScanEye).
					Filter(&p.Stage, models.StageInReview).
					Constraint(&p.ReviewerID, table.IsNull()).
					BadgeCount().
					BadgeColor(schema.ColorWarning),
				table.NewTab("scheduled").Label(newsroom.Words.Label("posts.tab_scheduled")).Icon(schema.IconClock).QueryFunc(scheduled).BadgeCount(),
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
				).Label(newsroom.Words.Label("posts.editorial")),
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
				export.NewColumn(&p.CanonicalURL).Label(newsroom.Words.Label("posts.original_url")),
				export.NewRelationshipColumn(&p.Tags, "name").Label(newsroom.Words.Label("posts.tags")).Separator("; "),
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
				imports.NewColumn(&p.CanonicalURL).Label(newsroom.Words.Label("posts.original_url")).Guess("Original URL").RequiredMapping().Example("https://partner.example/async-traits"),
				imports.NewColumn(&p.Excerpt).Example("What changes for libraries"),
				imports.NewRelationshipColumn(&p.Category, "name").Label(newsroom.Words.Label("posts.category")).Guess("Category").Fallback("News").Example("Rust"),
				imports.NewColumn(&p.ExpiresOn).Label(newsroom.Words.Label("posts.licence_ends")).Guess("Licence ends").CastFunc(dayFirst).Example("31/12/2026"),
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
			addComment(comments),
			action.NewEditAction(),
		).
		RecordSubNavigation(postPages()).PageHeadingFunc(postHeading("posts.subheading")).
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
		table.NewTextColumn(&p.Stage).Badge().Labels(stageLabels()...).Colors(stageValueColors()...).Toggleable().CardBadge(),
		table.NewRelationshipTextColumn(&p.User, "name").Label(newsroom.Words.Label("posts.author")).URLToRelated().Sortable().Searchable().CardMeta(),
		table.NewSelectColumn(&p.CategoryID).Relationship(&p.Category, "name").Label(newsroom.Words.Label("posts.category")).Placeholder(newsroom.Words.Label("search.uncategorized")).SearchableOptions().VisibleFor(policies.ViewAnyCategories),
	).ColumnGroup(table.NewColumnGroup(newsroom.Words.Label("posts.publishing"),
		table.NewIconColumn(&p.Published).Boolean().Alignment(schema.AlignmentCenter),
		table.NewTextColumn(&p.PublishedAt).DateTime().SinceTooltip().Sortable().CardMeta(),
		table.NewTextColumn(&p.ExpiresOn).Date().ToggleableHiddenByDefault(),
		table.NewToggleColumn(&p.Featured).OnIcon(schema.IconPin).OffIcon(schema.IconPinOff).VisibleFor(policies.FeaturePosts).ToggleableHiddenByDefault(),
	)).Columns(
		table.NewTextInputColumn(&p.ReadingTime).Suffix(newsroom.Words.Label("posts.minutes")).VisibleFrom(schema.ContainerSize3XL).ToggleableHiddenByDefault(),
		table.NewTextColumn(&p.SubmittedAt).Label(newsroom.Words.Label("posts.submitted")).Since().Sortable().ToggleableHiddenByDefault(),
		table.NewTextColumn(&p.Fee).Money("VND").Default(0).Summarize(table.NewSum().Label(newsroom.Words.Label("widgets.fees"))).VisibleFor(policies.ViewFee).ToggleableHiddenByDefault(),
		table.NewCountTextColumn(&p.Comments).Label(newsroom.Words.Label("posts.comments")).Numeric(0),
		// A post that draws abuse closes its comments from the list.
		table.NewCheckboxColumn(&p.CommentsEnabled).Label(newsroom.Words.Label("posts.comments_open")).ToggleableHiddenByDefault(),
		// Covers are landscape, as the website crops them.
		table.NewImageColumn(&p.Cover).Alt(newsroom.Words.Label("posts.cover")).Disk("local").ImageWidth(48).ImageHeight(32).ToggleableHiddenByDefault(),
		table.NewTextColumn(&p.CreatedAt).DateTime().Label(newsroom.Words.Label("posts.created")).Sortable().ToggleableHiddenByDefault(),
	).Filters(
		table.NewTernaryFilter(&p.Published),
		table.NewTernaryFilter(&p.Cover).Placeholder(newsroom.Words.Label("posts.with_or_without_cover")).
			TrueLabel(newsroom.Words.Label("posts.with_cover")).FalseLabel(newsroom.Words.Label("posts.without_cover")),
		table.NewSelectFilter(&p.Stage).EnumOptions(workflow...).Multiple().Placeholder(newsroom.Words.Label("posts.any_stage")),
		// Only writers sign posts, and the desk tells the freelancers
		// from the staff writers.
		table.NewRelationshipSelectFilter(&p.User, "name").Label(newsroom.Words.Label("posts.author")).
			QueryFunc(func(_ context.Context, query *model.Builder[models.User], _ *models.User) *model.Builder[models.User] {
				return query.WhereIn("role", []models.Role{models.RoleAuthor, models.RoleContributor})
			}).
			OptionLabelFunc(func(ctx context.Context, writer *models.User) string {
				if writer.Role == models.RoleContributor {
					return newsroom.Words.MessageWith(ctx, "posts.freelance", map[string]string{"name": writer.Name})
				}
				return writer.Name
			}),
		table.NewRelationshipSelectFilter(&p.Category, "name").Label(newsroom.Words.Label("posts.category")).
			Preload().EmptyOption().EmptyOptionLabel(newsroom.Words.Label("search.uncategorized")),
		table.NewQueryFilter("mine").Label(newsroom.Words.Label("posts.mine")).Toggle().QueryFunc(mine),
		// The desk finds the posts that have waited in review since
		// before a day.
		table.NewDateFilter(&p.SubmittedAt).Label(newsroom.Words.Label("posts.submitted_for_review")),
		table.NewQueryTernaryFilter("has_comments").Label(newsroom.Words.Label("posts.has_comments")).QueryFunc(hasComments),
		// Two narrow number fields fit side by side at every width, a
		// filter's column included.
		table.NewFormQueryFilter("reading_time", func(i *ReadingTime) *form.Form {
			return form.New(
				form.NewTextInput(&i.Min).Label(newsroom.Words.Label("dashboard.from")).Integer().MinValue(1).Suffix(newsroom.Words.Label("posts.minutes")).ColumnSpan(1),
				form.NewTextInput(&i.Max).Label(newsroom.Words.Label("dashboard.to")).Integer().MinValue(1).Suffix(newsroom.Words.Label("posts.minutes")).ColumnSpan(1),
			).ResponsiveColumns(schema.NewResponsive(2))
		}).
			Label(newsroom.Words.Label("posts.reading_time")).
			QueryFunc(readingTime).
			IndicatorsFunc(readingTimeChips),
	).
		// The editors' weekly plan: every stage's posts together, in
		// the workflow's order, or every section's, when the desk plans
		// the website's front pages: it opens the ones it works on.
		Groups(
			table.NewGroup(&p.Stage).EnumLabels(workflow...).Collapsible(),
			table.NewRelationshipGroup(&p.Category, "name").Label(newsroom.Words.Label("posts.section")).Collapsed(),
		).
		// The desk's planning meeting moves the posts from an idea to
		// ready, and a writer hands their own draft to it.
		Board(table.NewBoard(&p.Stage).
			Columns(workflow...).
			Colors(stageValueColors()...).
			Icons(stageValueIcons()...).
			CanMoveFunc(mayMove)).
		DefaultSortBy(
			table.NewSort(&p.Stage, table.SortDirectionAsc),
			table.NewSort(&p.PublishedAt, table.SortDirectionDesc),
		).
		// An editor finds a post by a phrase of its text, its writer,
		// its URL or its ID, the most relevant first, or by the subject
		// of a newsletter issue that led with it.
		SearchPlaceholder(newsroom.Words.Label("posts.search")).
		Searchable(&p.ID, &p.Slug, &p.Excerpt, &p.Content, table.NewRelatedSearch(&p.Issues, "subject")).
		SearchMode(schema.SearchModeFullText).
		SearchLanguage("english_unaccent").
		SearchVector().
		// Editors combine several of the filters at once, in a modal
		// wide enough for them: the six choices three to a row, and the
		// review's date, "Has comments" and the reading time's two
		// fields on a row below. A phone stacks them.
		FiltersLayout(schema.FiltersLayoutModal).
		FiltersFormWidth(schema.Width4XL).
		FiltersFormSchema(
			table.NewResponsiveFiltersGrid(schema.Responsive[int]{Default: new(1), At: map[schema.ContainerSize]int{
				schema.ContainerSizeSM: 2, schema.ContainerSize3XL: 3, schema.ContainerSize6XL: 6,
			}}).Filters("published", "cover", "stage", "user", "category", "mine"),
			table.NewResponsiveFiltersGrid(schema.Responsive[int]{Default: new(1), At: map[schema.ContainerSize]int{
				schema.ContainerSize3XL: 3,
			}}).Filters("submitted_at", "has_comments", "reading_time"),
		).
		Selectable().
		ColumnManagerLayout(schema.ColumnManagerLayoutModal).
		ColumnManagerColumns(2).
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
		body = newsroom.Words.MessageWith(ctx, "posts.saved_live", map[string]string{"title": post.Title})
	}
	toast := halogen.NewNotification(newsroom.Words.Message(ctx, "posts.saved")).Status(schema.StatusSuccess).Body(body)
	if view, err := posts.ViewURL(ctx, post); err == nil {
		toast.Actions(halogen.NewNotificationAction("View").Label(newsroom.Words.Message(ctx, "posts.saved_view")).URL(view))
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

func mine(_ context.Context, query *model.Builder[models.Post], user *models.User) *model.Builder[models.Post] {
	return query.WhereEq("user_id", user.ID)
}

// Without the comments in the trash.
func hasComments(_ context.Context, query *model.Builder[models.Post], _ *models.User, answered bool) *model.Builder[models.Post] {
	kept := func(comments *model.Builder[models.Comment]) *model.Builder[models.Comment] {
		return comments.WhereNull("deleted_at")
	}
	if answered {
		return query.HasWhere("comments", kept)
	}

	return query.DoesntHaveWhere("comments", kept)
}

// ReadingTime is the reading time filter's input: the posts that read in
// at least Min and at most Max minutes.
type ReadingTime struct {
	Min *int32 `json:"min"`
	Max *int32 `json:"max"`
}

func readingTime(_ context.Context, query *model.Builder[models.Post], _ *models.User, input *ReadingTime) *model.Builder[models.Post] {
	if input.Min != nil {
		query = query.WhereGe("reading_time", *input.Min)
	}
	if input.Max != nil {
		query = query.WhereLe("reading_time", *input.Max)
	}

	return query
}

func readingTimeChips(ctx context.Context, input *ReadingTime) []*table.Indicator {
	var chips []*table.Indicator
	if input.Min != nil {
		reads := newsroom.Words.MessageWith(ctx, "posts.reads_at_least", map[string]string{"minutes": strconv.Itoa(int(*input.Min))})
		chips = append(chips, table.NewIndicator(reads).Removing(&input.Min))
	}
	if input.Max != nil {
		reads := newsroom.Words.MessageWith(ctx, "posts.reads_at_most", map[string]string{"minutes": strconv.Itoa(int(*input.Max))})
		chips = append(chips, table.NewIndicator(reads).Removing(&input.Max))
	}

	return chips
}

func scheduled(_ context.Context, query *model.Builder[models.Post], _ *models.User) *model.Builder[models.Post] {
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

// Definition shows the action on the posts that aren't published yet, with
// the headline that readers will see in its modal.
func (Publish) Definition(d *action.Definition[models.Post, PublishInput]) *action.Definition[models.Post, PublishInput] {
	return d.Label(newsroom.Words.Label("posts.publish")).
		Color(schema.ColorSuccess).
		RequiresConfirmation().
		ModalDescriptionFunc(func(_ context.Context, post *models.Post) i18n.Label {
			return newsroom.Words.LabelWith("posts.publish_description", map[string]string{"title": post.Title})
		}).
		// Alt and Shift with P, which a field's typing never presses.
		KeyBindings(action.NewKeyBinding(action.KeyP).Alt().Shift()).
		Schema(func(in *PublishInput) []form.Component {
			return []form.Component{
				form.NewDateTimePicker(&in.PublishedAt).
					Label(newsroom.Words.Label("posts.publish_at")).
					MinDate(date.Date{Year: 2019, Month: time.April, Day: 1}).
					HelperText(newsroom.Words.Label("posts.publish_at_help")),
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
		published, err := openThePost(ctx, p.posts, halogen.NewNotification(newsroom.Words.Label("posts.notifications.published")), post)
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

	return action.Notify(halogen.NewNotification(newsroom.Words.Message(ctx, "posts.published")).
		Status(schema.StatusSuccess).
		Body(post.Title).
		Persistent().
		Actions(halogen.NewNotificationAction(newsroom.Words.Message(ctx, "posts.view")).URL(view))), nil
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
		Actions(halogen.NewNotificationAction("Open the post").Label(newsroom.Words.Label("posts.notifications.open")).URL(edit).MarkAsRead()), nil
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
	return d.Label(newsroom.Words.Label("posts.schedule_instead")).
		Schema(func(in *SchedulePostInput) []form.Component {
			return []form.Component{
				form.NewDateTimePicker(&in.PublishOn).
					Required().
					AfterDate(form.RelativeDateNow).
					HelperText(newsroom.Words.Label("posts.publish_on_help")),
			}
		}).
		ModalHeading(newsroom.Words.Label("posts.schedule_heading")).
		ModalSubmitActionLabel(newsroom.Words.Label("posts.schedule")).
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

	return action.Success(newsroom.Words.Message(ctx, "posts.scheduled")), nil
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
	return d.Label(newsroom.Words.Label("posts.publish_selected")).
		RequiresConfirmation().
		ModalDescription(newsroom.Words.Label("posts.publish_selected_description")).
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
		return action.Skip(newsroom.Words.Message(ctx, "posts.not_ready"))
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
	return d.Label(newsroom.Words.Label("posts.publish_now"))
}

// Authorize lets the staff who publish posts run it.
func (PublishNow) Authorize(ctx context.Context, user *models.User, _ *models.Post) error {
	return policies.PublishPosts()(ctx, user)
}

// Handle sets the form's Published and its date.
func (PublishNow) Handle(ctx context.Context, state *form.State, p *models.Post, _ *models.User) (*action.Result, error) {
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
		Title(newsroom.Words.Label("posts.tags")).
		Icon(schema.IconTags).
		RecordTitleAttribute(func(t *models.Tag) *string { return &t.Name }).
		Form(func(t *models.Tag) *form.Form {
			return form.New(
				form.NewTextInput(&t.Name).Required().MaxLength(255),
				form.NewTextInput(&t.Handle).Required().MaxLength(255).Rules(rule.AlphaNum),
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
			action.NewAttachAction().Preload().SearchColumns("handle", "name"),
		).
		RecordActions(action.NewEditAction(), action.NewDetachAction()).
		ToolbarActions(action.NewDetachBulkAction())
}

// allTags opens the tags' list, where an editor deletes a tag and reads how
// many posts carry it.
func allTags(tags *Resource[models.Tag]) *action.ResourceURLAction {
	return action.NewResourceURLAction("Tags").Label(newsroom.Words.Label("posts.tags")).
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
		Label(newsroom.Words.Label("posts.open_original")).
		Icon(schema.IconExternalLink).
		URLFunc(func(_ context.Context, post *models.Post) (string, error) {
			if post.CanonicalURL == nil {
				return "", nil
			}
			return *post.CanonicalURL, nil
		}).
		OpenURLInNewTab()
}

// The link works for a day, and the writer may send it to whoever they
// interviewed to check their quotes.
func previewPost() *action.URLAction[models.Post] {
	return action.NewURLAction[models.Post]("Preview").
		Label(newsroom.Words.Label("posts.preview")).
		URLFunc(func(ctx context.Context, post *models.Post) (string, error) {
			return urls.TemporarySignedRoute(ctx, "posts.preview", 24*time.Hour, post.ID)
		}).
		OpenURLInNewTab()
}

// As when a reader sends their comment by email and a moderator files it.
func addComment(comments *Resource[models.Comment]) *action.URLAction[models.Post] {
	return action.NewURLAction[models.Post]("Add comment").
		Label(newsroom.Words.Label("posts.add_comment")).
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

	return web.Errorf(http.StatusConflict, "%s", newsroom.Words.MessageWith(ctx, "posts.slug_taken", map[string]string{"slug": post.Slug}))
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
		return auth.Deny(models.Records.Message(ctx, "refusals.editors_review"))
	case user.Role.IsWriter():
		return SubmitForReview{}.Authorize(ctx, user, post)
	case ready && (post.Excerpt == nil || strings.TrimSpace(*post.Excerpt) == ""):
		return auth.Deny(models.Records.Message(ctx, "refusals.ready_needs_excerpt"))
	}

	return nil
}

func pinned(p *models.Post) schema.Icon {
	if p.Featured {
		return schema.IconPin
	}

	return ""
}

func stageColors() map[string]schema.Color {
	colors := map[string]schema.Color{}
	for _, stage := range workflow {
		colors[string(stage)] = stage.Color()
	}

	return colors
}

func stageIcons() map[string]schema.Icon {
	icons := map[string]schema.Icon{}
	for _, stage := range workflow {
		icons[string(stage)] = stage.Icon()
	}

	return icons
}

func visibilityDescriptions() map[string]i18n.Label {
	descriptions := map[string]i18n.Label{}
	for _, visibility := range []models.Visibility{models.VisibilityPublic, models.VisibilityMembers, models.VisibilityPrivate} {
		descriptions[string(visibility)] = visibility.Description()
	}

	return descriptions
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
	return d.Label(newsroom.Words.Label("posts.sync_feed")).
		RequiresConfirmation().
		ModalDescription(newsroom.Words.Label("posts.sync_feed_description"))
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
		return action.Danger(newsroom.Words.Message(ctx, "posts.feed_unreachable")), nil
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

	return action.Success(newsroom.Words.MessageWith(ctx, "posts.feed_synced", map[string]string{
		"filed": strconv.Itoa(filed), "updated": strconv.Itoa(updated),
	})), nil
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
		return web.Errorf(http.StatusConflict, "%s", newsroom.Words.MessageWith(ctx, "posts.too_many_drafts", map[string]string{"count": strconv.Itoa(drafts)}))
	}

	return nil
}
