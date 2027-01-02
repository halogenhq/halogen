package admin

import (
	"context"
	"encoding/csv"
	"io"
	"maps"
	"net/http"
	"slices"
	"strconv"
	"time"

	documents "github.com/halogenhq/halogen-documents/go"
	"go.laravel.com/auth"
	"go.laravel.com/date"
	"go.laravel.com/hash"
	"go.laravel.com/lang"
	"go.laravel.com/model"
	"go.laravel.com/web"

	"halogenhq.dev/halogen"
	"halogenhq.dev/halogen/accounts"
	"halogenhq.dev/halogen/action"
	"halogenhq.dev/halogen/ai"
	"halogenhq.dev/halogen/entries"
	"halogenhq.dev/halogen/export"
	"halogenhq.dev/halogen/form"
	"halogenhq.dev/halogen/schema"
	"halogenhq.dev/halogen/table"

	"demo/models"
	"demo/policies"
)

// StaffInput is what the staff form asks besides the user's columns.
type StaffInput struct {
	// PasswordConfirmation is the new password typed again, which Confirmed
	// compares with it.
	PasswordConfirmation string `json:"password_confirmation"`
}

// Staff is the magazine's staff, shared by every title: a list that
// searches and sorts them by name and counts each one's posts, and the form
// of each one's profile, whose role only the record's own action changes.
// Under a staff member's record, their posts and the posts they review, each
// in a tab. A colleague added here is invited, as from the settings page:
// the same account, whose password nobody else types, and the same mail. A
// writer reaches their own record alone, and a moderator none.
// A staff member who still writes posts stays until they're handed over,
// and a bulk delete skips them.
// Its Top writers lens is for the newsroom's meeting, where the editors
// thank the busiest writers of the last 90 days.
// posts is the posts resource, whose pages a published post's toasts open.
func Staff(posts *Resource[models.Post]) *Resource[models.User] {
	return panels.NewResource[models.User]().
		WithoutTenantScope().
		Slug("staff").
		ModelLabel("staff member").
		PluralModelLabel("staff").
		NavigationLabel("Staff").
		GloballySearchableAttributes(func(p *models.User) []any { return []any{&p.Name, &p.Email} }).
		RecordTitleAttribute(func(u *models.User) *string { return &u.Name }).
		// An admin puts back a member's name or email that a mistaken edit changed.
		Restorable().
		QueryFunc(func(_ context.Context, query *model.Builder[models.User], user *models.User) (*model.Builder[models.User], error) {
			if user.Role.IsWriter() {
				return query.Where("id", "=", user.ID), nil
			}
			return query, nil
		}).
		Policy(Policy[models.User]{
			Owner:   "UserPolicy",
			ViewAny: policies.ViewAnyStaff,
			Create:  policies.InviteStaff,
			View:    policies.ViewStaffMember,
			Update:  policies.UpdateStaffMember,
			Delete:  policies.DeleteStaffMember,
			// An admin revokes the token that a contributor forgot on an
			// old laptop.
			RevokeAIAccess: policies.RevokeAIAccess,
		}).
		// An AI client reads who works at the newsroom, never the token of
		// the magazine's own API that an admin sees on a colleague's
		// profile.
		AI(func(u *models.User) *ai.Access { return ai.NewReadAccess().WithoutFields(&u.APIToken) }).
		BeforeDelete(handedOver).
		ViewHeaderActions(staffActivity()).
		CreateRecordFunc(invite).
		MutateBeforeSave(func(ctx context.Context, data *form.FormData[models.User], _ *models.User) error {
			typed, ok := data.Get(&data.Record().Password)
			if !ok {
				return nil
			}
			hashed, err := hash.Make(ctx, typed)
			if err != nil {
				return err
			}
			data.Set(&data.Record().Password, hashed)
			return nil
		}).
		FormWithExtra(func(u *models.User, in *StaffInput) *form.Form {
			return staffForm(u, in,
				form.NewTextInput(&u.Name).Required().MaxLength(255),
				form.NewTextInput(&u.Email).Email().Required().MaxLength(255).Unique().LiveValidation(),
				// Most new staff write; only admins decide otherwise. A role
				// changes later through the record's own action, which asks the
				// admin to confirm it's them.
				form.NewSelect(&u.Role).EnumOptions(roles...).Required().Default(models.RoleAuthor).
					EditableFor(policies.AssignRole).DisabledOn(schema.OperationEdit),
				form.NewTextarea(&u.Bio).Rows(3).MaxLength(500).HiddenOn(schema.OperationCreate),
				// Staff away from the newsroom read every time in their own
				// zone.
				timeZoneSelect(&u.Timezone).HiddenOn(schema.OperationCreate),
				// The website shows the portrait too, so it has a public URL.
				// A round portrait, which the staff page and the website crop
				// alike.
				form.NewFileUpload(&u.Avatar).
					Avatar().
					CircleCropper().
					Disk("public").
					Directory("avatars").
					Visibility(schema.FileVisibilityPublic).
					MaxSize(1024).
					HiddenOn(schema.OperationCreate),
				// Only the profile tells when the email was verified.
				entries.NewTextEntry(&u.EmailVerifiedAt).Label("Email verified").Placeholder("Not verified").DateTime().VisibleOn(schema.OperationView),
			)
		}).
		Table(func(u *models.User) *table.Table {
			return table.New(
				// The name beside it says who.
				table.NewImageColumn(&u.Avatar).
					Decorative().
					Disk("public").
					Circular().
					ImageSize(32).
					DefaultURL("/avatars/default.svg"),
				table.NewTextColumn(&u.Name).Sortable().Searchable(),
				table.NewTextColumn(&u.Email).Sortable().Searchable().Toggleable(),
				table.NewTextColumn(&u.Role).Badge().EnumLabels(roles...),
				table.NewCountTextColumn(&u.Posts).Label("Posts").Numeric(0).Sortable(),
				table.NewSumTextColumn(&u.Posts, func(p *models.Post) **int64 { return &p.Fee }).Label("Fees").Money("VND").
					HeaderTooltip("What the magazine paid for their posts").
					Sortable().
					VisibleFor(policies.ViewFee),
				table.NewAvgTextColumn(&u.Posts, func(p *models.Post) **int32 { return &p.ReadingTime }).Label("Average reading time").
					WrapHeader().Width("9rem").Numeric(1).Suffix(" min").Sortable().Toggleable(),
			).
				Filters(
					table.NewTernaryFilter(&u.EmailVerifiedAt).Name("verified").Label("Email verified"),
					// An editor plans a call across the newsroom by the zones that
					// colleagues read the panel in.
					table.NewQuerySelectFilter("time_zone").
						Label("Time zone").
						Multiple().
						SearchResultsFunc(timeZonesMatching).
						OptionLabelsFunc(timeZoneLabels).
						QueryFunc(inTimeZones),
				)
		}).
		Lenses(topWriters()).
		// An admin sends a freelancer a statement of what the magazine
		// owes them from their row.
		RecordActions(action.NewActionGroup(
			action.NewViewAction(),
			action.NewEditAction(),
			action.NewRecordAction(ChangeRole{}),
			documents.NewOpenAction(FeeStatement{}),
			documents.NewEmailAction(FeeStatement{}),
			documents.NewRemakeAction(FeeStatement{}),
			action.NewRecordAction(DownloadFeeStatement{}),
			action.NewRecordAction(ResetMultiFactorAuthentication{}),
			accounts.NewImpersonateAction(),
			action.NewDeleteAction(),
		)).
		IndexHeaderActions(action.NewResourceAction(DownloadAllFeeStatements{})).
		ToolbarActions(action.NewActionGroup(
			documents.NewOpenBulkAction(FeeStatement{}),
			action.NewBulkCollectionAction(DownloadFeeStatements{}),
			action.NewDeleteBulkAction(),
		)).
		RelationManagers(StaffPosts(posts), Reviews(), Beats()).
		// A staff member's pages: their profile, its editing, and their
		// contact details, which the newsroom keeps current on a page of
		// their own.
		RecordSubNavigation(panels.NewSubNavigation[models.User]().View().Edit().Page(ContactDetails()).Page(accessPage()))
}

// The writers of the last 90 days, from the most posts that readers got down.
func topWriters() *halogen.Lens[models.User, models.User] {
	return panels.NewLens[models.User]("top-writers").
		Label("Top writers").
		Icon(schema.IconTrophy).
		Table(func(u *models.User) *table.Table {
			return table.New(
				table.NewImageColumn(&u.Avatar).
					Decorative().
					Disk("public").
					Circular().
					ImageSize(32).
					DefaultURL("/avatars/default.svg"),
				table.NewTextColumn(&u.Name).Searchable(),
				table.NewTextColumn(&u.Role).Badge().EnumLabels(roles...),
				table.NewCountTextColumn(&u.RecentPosts).Label("Posts in 90 days").Numeric(0),
				table.NewSumTextColumn(&u.RecentPosts, func(p *models.Post) **int64 { return &p.Fee }).Label("Fees in 90 days").Money("VND").
					VisibleFor(policies.ViewFee),
			).
				DefaultSortBy(table.NewNamedSort("output", table.SortDirectionDesc).
					OrderFunc(func(query *model.Builder[models.User], direction table.SortDirection) *model.Builder[models.User] {
						if direction == table.SortDirectionDesc {
							return query.OrderByCountDesc("recent_posts")
						}
						return query.OrderByCount("recent_posts")
					})).
				EmptyStateHeading("No posts in the last 90 days")
		}).
		Scope(func(query *model.Builder[models.User]) *model.Builder[models.User] {
			return query.Has("recent_posts")
		})
}

var roles = []models.Role{models.RoleAdmin, models.RoleEditor, models.RoleAuthor, models.RoleContributor, models.RoleModerator, models.RoleViewer}

// DownloadFeeStatement downloads what the magazine owes a freelance writer:
// a CSV file of their posts that carry a fee, newest first, which accounts
// reconciles with the writer's invoice. The rows stream as they are read,
// so a long-standing writer's statement never has to fit in memory. Only
// admins, who see the fees, download one.
type DownloadFeeStatement struct{}

// Definition labels the action and lets it answer with the file.
func (DownloadFeeStatement) Definition(d *action.Definition[models.User, struct{}]) *action.Definition[models.User, struct{}] {
	return d.Label("Download fee statement").Icon(schema.IconDownload).Downloads()
}

// Authorize lets the admins, who see the fees, download a statement.
func (DownloadFeeStatement) Authorize(ctx context.Context, user *models.User, _ *models.User) error {
	if err := policies.ViewFee()(ctx, user); err != nil {
		return auth.Deny(lang.Get(ctx, "Only admins see what the magazine pays"))
	}

	return nil
}

// Handle streams the statement of member's posts that carry a fee.
func (DownloadFeeStatement) Handle(ctx context.Context, member *models.User, _ *models.User, _ struct{}) (*action.Result, error) {
	posts := model.Query[models.Post]().Where("user_id", "=", member.ID).WhereNotNull("fee").Latest()

	header := []string{
		lang.Get(ctx, "Title"),
		lang.Get(ctx, "Published at"),
		lang.Get(ctx, "Fee (VND)"),
	}
	file := lang.Get(ctx, ":name fee statement", "name", member.Name) + ".csv"

	return action.Download(file, func(w io.Writer) error {
		rows := csv.NewWriter(w)
		if err := rows.Write(header); err != nil {
			return err
		}
		for post, err := range posts.Cursor(ctx) {
			if err != nil {
				return err
			}
			published := ""
			if post.PublishedAt != nil {
				published = post.PublishedAt.Format(time.RFC3339)
			}
			if err := rows.Write([]string{post.Title, published, strconv.FormatInt(*post.Fee, 10)}); err != nil {
				return err
			}
		}
		rows.Flush()

		return rows.Error()
	}), nil
}

// DownloadFeeStatements downloads what the magazine owes the selected writers
// in one file, which accounts reconciles with their invoices at the end of the
// month.
type DownloadFeeStatements struct{ DownloadFeeStatement }

// Definition labels the action and lets it answer with the file.
func (DownloadFeeStatements) Definition(d *action.Definition[models.User, struct{}]) *action.Definition[models.User, struct{}] {
	return d.Label("Download fee statements").Icon(schema.IconDownload).Downloads().DeselectRecordsAfterCompletion()
}

// Handle streams the posts of members that carry a fee, a writer after the
// other.
func (DownloadFeeStatements) Handle(ctx context.Context, members []*models.User, _ *models.User, _ struct{}) (*action.Result, error) {
	names := make(map[int64]string, len(members))
	for _, member := range members {
		names[member.ID] = member.Name
	}
	posts := func() *model.Builder[models.Post] {
		return model.Query[models.Post]().WhereIn("user_id", slices.Collect(maps.Keys(names))).WhereNotNull("fee")
	}
	if any, err := posts().Exists(ctx); err != nil {
		return nil, err
	} else if !any {
		return action.Danger("None of them has a post with a fee"), nil
	}

	header := []string{
		lang.Get(ctx, "Writer"),
		lang.Get(ctx, "Title"),
		lang.Get(ctx, "Published at"),
		lang.Get(ctx, "Fee (VND)"),
	}

	return action.Download(lang.Get(ctx, "Fee statements")+".csv", func(w io.Writer) error {
		rows := csv.NewWriter(w)
		if err := rows.Write(header); err != nil {
			return err
		}
		for post, err := range posts().OrderBy("user_id").Latest().OrderByDesc("id").Cursor(ctx) {
			if err != nil {
				return err
			}
			published := ""
			if post.PublishedAt != nil {
				published = post.PublishedAt.UTC().Format(time.RFC3339)
			}
			if err := rows.Write([]string{names[post.UserID], post.Title, published, strconv.FormatInt(*post.Fee, 10)}); err != nil {
				return err
			}
		}
		rows.Flush()

		return rows.Error()
	}), nil
}

// DownloadAllFeeStatements makes one file of what every writer was ever paid,
// which the auditors ask for at the end of the year. The archive takes longer
// than a request to read, so the admin learns in the bell that the file is
// ready.
type DownloadAllFeeStatements struct{}

// Definition puts the action on the queue and lets it answer with the file.
func (DownloadAllFeeStatements) Definition(d *action.Definition[struct{}, struct{}]) *action.Definition[struct{}, struct{}] {
	return d.Label("Download all fee statements").Icon(schema.IconDownload).Downloads().Queued()
}

// Authorize lets the admins, who see the fees, download the statements.
func (DownloadAllFeeStatements) Authorize(ctx context.Context, user *models.User) error {
	return DownloadFeeStatement{}.Authorize(ctx, user, nil)
}

// Handle writes the statements of the whole staff.
func (DownloadAllFeeStatements) Handle(ctx context.Context, user *models.User, _ struct{}) (*action.Result, error) {
	staff, err := model.Query[models.User]().Get(ctx)
	if err != nil {
		return nil, err
	}
	writers := make([]*models.User, len(staff))
	for i := range staff {
		writers[i] = &staff[i]
	}

	return DownloadFeeStatements{}.Handle(ctx, writers, user, struct{}{})
}

// A staff member's posts go with them, so they are handed over first.
func handedOver(ctx context.Context, member *models.User) error {
	posts, err := model.Query[models.Post]().Where("user_id", "=", member.ID).Count(ctx)
	if err != nil {
		return err
	}
	if posts > 0 {
		return web.Errorf(http.StatusConflict, "%s", lang.Get(ctx, ":name still writes :count posts. Hand them over before deleting them.", "name", member.Name, "count", posts))
	}

	return nil
}

// StaffPosts is a writer's work, under their staff record, whose modal files
// and tags a post, and whose rows publish a draft as the posts list does. An
// editor, who can't edit an admin's record, publishes the admin's drafts from
// its View page. A post created here is theirs. The tab counts the posts once the page shows,
// and the table pages by previous and next only, without counting them
// again. A moderator or a viewer writes nothing, so their record has no
// Posts tab. An editor finds what the writer has for a section, or for a
// newsletter's slot by its length. Its posts never share an address, as the
// posts list's don't. An admin exports one writer's posts, with the fee of
// each, for their fee review. posts is the posts resource, whose pages a
// published post's toasts open.
func StaffPosts(posts *Resource[models.Post]) *halogen.RelationManager[models.User, models.Post, models.User] {
	return panels.NewRelationManager(func(u *models.User) *[]models.Post { return &u.Posts }).
		Title("Posts").
		Icon(schema.IconNewspaper).
		AfterCreate(uniqueSlug).
		AfterSave(uniqueSlug).
		RecordTitleAttribute(func(p *models.Post) *string { return &p.Title }).
		BadgeFunc(func(ctx context.Context, owner *models.User) (*schema.NavigationBadge, error) {
			posts, err := model.Related[models.Post](owner, "posts").Count(ctx)
			if err != nil || posts == 0 {
				return nil, err
			}
			return &schema.NavigationBadge{Label: strconv.Itoa(posts)}, nil
		}).
		VisibleFunc(func(owner, _ *models.User) bool { return owner.Role.CanEdit() || owner.Role.IsWriter() }).
		Form(func(p *models.Post) *form.Form {
			return form.New(
				form.NewTextInput(&p.Title).Required().MaxLength(255),
				form.NewSelect(&p.Stage).EnumOptions(workflow...).Default(models.StagePitch),
				form.NewSelect(&p.CategoryID).Relationship(&p.Category, &p.Category.Name).Label("Category"),
				// An editor who files a writer's pitch tags it with a topic the
				// magazine hasn't covered yet.
				form.NewBelongsToManySelect(&p.Tags, func(t *models.Tag) *string { return &t.Name }).CreateOptionForm(),
			)
		}).
		Table(func(p *models.Post) *table.Table {
			return table.New(
				table.NewTextColumn(&p.Title).Sortable().Searchable(),
				table.NewTextColumn(&p.Stage).Badge().EnumLabels(workflow...).EnumColors(workflow...),
				table.NewIconColumn(&p.Published).Boolean(),
				table.NewTextColumn(&p.PublishedAt).Date().Sortable(),
				table.NewTextColumn(&p.Fee).Money("VND").Default(0).VisibleFor(policies.ViewFee),
			).Filters(
				table.NewRelationshipSelectFilter(&p.Category, &p.Category.Name).Label("Category"),
				readingTimeFilter(),
			).SimplePaginate()
		}).
		// The writer's posts as the table lists them, the fee among their
		// columns for those who see it.
		Export(func(*models.Post) *export.Exporter { return export.New() }).
		RecordActions(action.NewEditAction(), action.NewRecordAction(Publish{posts: posts}), action.NewDeleteAction())
}

// Reviews is the posts a staff member reviews, which their record assigns to
// them and releases, among the posts that the posts resource gives the user,
// paged by cursor. A row opens the draft as its View page shows it in a modal,
// so the reviewer reads what they review without leaving the staff record. The
// tab counts the drafts that still await their review.
func Reviews() *halogen.RelationManager[models.User, models.Post, models.User] {
	return panels.NewRelationManager(func(u *models.User) *[]models.Post { return &u.ReviewedPosts }).
		Title("Reviews").
		Icon(schema.IconClipboardCheck).
		RecordTitleAttribute(func(p *models.Post) *string { return &p.Title }).
		BadgeFunc(func(ctx context.Context, owner *models.User) (*schema.NavigationBadge, error) {
			awaiting, err := model.Related[models.Post](owner, "reviewed_posts").Where("published", "=", false).Count(ctx)
			if err != nil || awaiting == 0 {
				return nil, err
			}
			return &schema.NavigationBadge{Label: strconv.Itoa(awaiting), Color: schema.ColorWarning, Tooltip: new(lang.Get(ctx, "Awaiting review"))}, nil
		}).
		Table(func(p *models.Post) *table.Table {
			return table.New(
				table.NewTextColumn(&p.Title).Searchable(),
				// A reviewer takes a writer's drafts together, so the queue sorts by its author, through its cursor too.
				table.NewTextColumn(&p.User.Name).Label("Author").URLToRelated().Sortable(),
			).CursorPaginate()
		}).
		// A published post awaits no review. An editor narrows the drafts by
		// author, section and stage in the posts' own table as they hand them
		// out.
		HeaderActions(action.NewAssociateAction().PickFromTable().Scope(func(query *model.Builder[models.Post]) *model.Builder[models.Post] {
			return query.Where("published", "=", false)
		})).
		RecordActions(action.NewViewAction(), action.NewDissociateAction())
}

// Beats is a staff member's beats: the sections they cover, each with
// whether they lead its editors and since when they cover it, which the
// beat's join row holds. An editor attaches a section from the title's
// sections, saying both as it does, changes both in a beat's edit modal
// beside the section's own fields, and detaches one, keeping the section
// itself.
func Beats() *halogen.RelationManager[models.User, models.Category, models.User] {
	return panels.NewRelationManager(func(u *models.User) *[]models.Category { return &u.Categories }).
		Title("Beats").
		Icon(schema.IconFolder).
		RecordTitleAttribute(func(c *models.Category) *string { return &c.Name }).
		Form(func(c *models.Category) *form.Form {
			return form.New(
				form.NewTextInput(&c.Name).Required().MaxLength(255),
				form.NewTextInput(&c.Slug).Required().MaxLength(255),
			)
		}).
		Table(func(c *models.Category) *table.Table {
			return table.New(
				table.NewTextColumn(&c.Name).Sortable().Searchable(),
				table.NewJoinRowIconColumn(func(b *models.Beat) *bool { return &b.LeadEditor }).Boolean(),
				table.NewJoinRowTextColumn(func(b *models.Beat) **date.Date { return &b.Since }).Date().Placeholder("Not recorded"),
			)
		}).
		JoinRowForm(func(b *models.Beat) *form.Form {
			return form.New(
				form.NewToggle(&b.LeadEditor),
				form.NewDatePicker(&b.Since).Label("Covering since"),
			)
		}).
		// A title runs a few dozen sections, which the picker lists as it
		// opens. Two under different parents may share a name, so the
		// sections' own table tells them apart by their slug.
		HeaderActions(action.NewAttachAction().Preload().PickFromTable()).
		RecordActions(action.NewEditAction(), action.NewDetachAction()).
		ToolbarActions(action.NewDetachBulkAction())
}
