package admin

import (
	"context"
	"fmt"
	"html/template"
	"strconv"
	"strings"
	"time"

	spatie "github.com/spatie/laravel-translatable-go"
	laravel "go.laravel.com"
	"go.laravel.com/auth"
	"go.laravel.com/date"
	"go.laravel.com/db"
	"go.laravel.com/event"
	"go.laravel.com/mail"
	"go.laravel.com/model"
	"go.laravel.com/queue"
	"go.laravel.com/urls"

	"halogenhq.dev/halogen/action"
	"halogenhq.dev/halogen/ai"
	"halogenhq.dev/halogen/api"
	"halogenhq.dev/halogen/form"
	"halogenhq.dev/halogen/i18n"
	"halogenhq.dev/halogen/richcontent"
	"halogenhq.dev/halogen/schema"
	"halogenhq.dev/halogen/table"
	"halogenhq.dev/halogen/tenancy"

	"demo/admin/newsroom"
	"demo/events"
	"demo/models"
	"demo/policies"
)

// The newsletter's own, which its send times read in.
const sendZone = "Asia/Ho_Chi_Minh"

// Issues is the newsletter's issues, which the editors compose step by step:
// each step validates before the next opens, and an issue that exists has
// been through them, so its edit page opens any step at once. The readers
// already have a sent issue, so its form no longer changes it. The editors
// plan each issue in its own thread.
func Issues() *Resource[models.Issue] {
	return panels.NewResource[models.Issue]().
		ModelLabel(newsroom.Words.Label("issues.model")).
		PluralModelLabel(newsroom.Words.Label("issues.plural")).
		NavigationLabel(newsroom.Words.Label("issues.navigation")).
		TenantOwnershipRelationship(func(i *models.Issue) *int64 { return &i.PublicationID }).
		Discussions().
		RecordTitleAttribute(func(i *models.Issue) *string { return &i.Subject }).
		Policy(Policy[models.Issue]{
			Owner:   "IssuePolicy",
			ViewAny: policies.ViewAnyIssues,
			Create:  policies.CreateIssue,
			Update:  policies.UpdateIssue,
			Delete:  policies.DeleteIssue,
		}).
		// An editor has an AI client send the issue they approved and follows
		// the send to the end.
		AI(func(*models.Issue) *ai.Access { return ai.NewReadAccess().Action[SendIssue]() }).
		// The newsletter's scheduler sends the week's issue at its time, and
		// follows the send at its run.
		API(func(*models.Issue) *api.Access { return api.NewReadAccess().Action[SendIssue]() }).
		FormLockedFunc(func(ctx context.Context, issue *models.Issue) (string, error) {
			if issue.Status == models.IssueStatusSent {
				return newsroom.Words.Message(ctx, "issues.locked"), nil
			}
			return "", nil
		}).
		Form(func(i *models.Issue) *form.Form {
			return form.New(form.NewWizard().
				SkippableOn(schema.OperationEdit).
				Step(form.NewStep(newsroom.Words.Label("issues.compose")).
					Description(newsroom.Words.Label("issues.compose_help")).
					Icon(schema.IconPenLine).
					Schema(
						form.NewTextInput(&i.Number).Required().MinValue(1).Unique().DisabledOn(schema.OperationEdit),
						form.NewTextInput(&i.Subject).Required().MaxLength(150),
						form.NewTextInput(&i.Preheader).
							Translatable().
							MaxLength(150).
							HelperText(newsroom.Words.Label("issues.preheader_help")),
						// The week opens with an article, or with the meetup
						// that comes up.
						form.NewMorphToSelect(&i.Lead,
							// The editor weighs the week's articles by section
							// and date before one leads.
							form.NewMorphToSelectType[models.Post]("title").Label(newsroom.Words.Label("issues.post")).TableSelect(),
							form.NewMorphToSelectType[models.Meetup]("title").
								Label(newsroom.Words.Label("issues.meetup")).
								QueryFunc(func(_ context.Context, query *model.Builder[models.Meetup], _ *models.User) *model.Builder[models.Meetup] {
									return query.WhereNull("cancelled_at")
								}).
								OptionDescriptionFunc(meetupTime),
						),
						// The note greets each reader by name, which the send
						// fills in. Email clients mangle tables, so its
						// toolbar has none.
						form.NewRichEditor(&i.Intro).
							Label(newsroom.Words.Label("issues.editors_note")).
							ToolbarButtons(
								[]schema.RichEditorTool{schema.RichEditorToolBold, schema.RichEditorToolItalic, schema.RichEditorToolLink},
								[]schema.RichEditorTool{schema.RichEditorToolBulletList, schema.RichEditorToolOrderedList},
								[]schema.RichEditorTool{schema.RichEditorToolMergeTags},
								[]schema.RichEditorTool{schema.RichEditorToolUndo, schema.RichEditorToolRedo},
							).
							MergeTags(
								form.Option(string(models.SubscriberTagFirstName), newsroom.Words.Label("subscribers.first_name")),
								form.Option(string(models.SubscriberTagEmail), newsroom.Words.Label("subscribers.email")),
							),
					)).
				Step(form.NewStep(newsroom.Words.Label("issues.sections")).
					Description(newsroom.Words.Label("issues.sections_help")).
					Icon(schema.IconLayoutList).
					Schema(sections(i))).
				Step(form.NewStep(newsroom.Words.Label("issues.schedule")).
					Description(newsroom.Words.Label("issues.schedule_help")).
					Icon(schema.IconCalendarClock).
					Schema(
						form.NewCallout(newsroom.Words.Label("issues.hanoi_time")).
							Description(newsroom.Words.Label("issues.hanoi_time_help")).
							Status(schema.StatusWarning),
						// What the editor checks before scheduling, since a
						// sent issue can't be taken back.
						form.NewUnorderedList(
							newsroom.Words.Label("issues.check_test"),
							newsroom.Words.Label("issues.check_links"),
							newsroom.Words.Label("issues.check_sponsor"),
						),
						form.NewToggleButtons(&i.TrackOpens).Boolean().Required().Default(false),
						// An issue is sent by the mailing, never by hand: the
						// editor sees where the issue ends up, but can't
						// choose it.
						form.NewRadio(&i.Status).
							Options(issueStatuses...).
							DisabledOptionsFunc(func(status string) bool { return status == string(models.IssueStatusSent) }).
							Inline().
							Required().
							Default(models.IssueStatusDraft),
						// The newsletter goes out on Monday mornings.
						form.NewDateTimePicker(&i.SendAt).
							Timezone(sendZone).
							DefaultFunc(nextMondayMorning).
							AfterDate(form.RelativeDateNow).
							VisibleWhen(form.Field(&i.Status).Eq(models.IssueStatusScheduled)).
							RequiredWhen(form.Field(&i.Status).Eq(models.IssueStatusScheduled)),
					)),
			)
		}).
		Table(func(i *models.Issue) *table.Table {
			return table.New(
				table.NewTextColumn(&i.Number).Prefix("#").Sortable(),
				table.NewTextColumn(&i.Subject).Searchable().Limit(60).CardTitle(),
				table.NewTextColumn(&i.Preheader).Translatable().Limit(60).Placeholder(newsroom.Words.Label("issues.no_preheader")).ToggleableHiddenByDefault(),
				table.NewTextColumn(&i.Status).Badge().
					Labels(issueStatusLabels()...).
					Colors(table.ValueColor(models.IssueStatusScheduled, schema.ColorWarning), table.ValueColor(models.IssueStatusSent, schema.ColorSuccess)).
					CardBadge(),
				// The issues that no one has scheduled yet come first, either
				// way. The send time reads in the newsletter's zone, as the
				// form sets it, wherever the editor is.
				table.NewTextColumn(&i.SendAt).Label(newsroom.Words.Label("issues.sends")).DateTime().Timezone(sendZone).Sortable().SortNulls(table.NullsFirst).CardMeta(),
				table.NewTextColumn(&i.SentAt).Label(newsroom.Words.Label("issues.sent")).DateTime().Sortable().CardMeta(),
				table.NewProgressColumn(&i.Reached).Label(newsroom.Words.Label("issues.reached")).Max(&i.Readers).CardMeta(),
			).
				// What the desk translates before an issue is scheduled.
				Filters(table.NewUntranslatedFilter(&i.Preheader).Label(newsroom.Words.Label("issues.preheader_untranslated"))).
				DefaultSort(&i.Number, table.SortDirectionDesc).
				// The desk watches a send reach its readers.
				LiveOnChannel[events.IssueReachedReaders]("issues.{tenant}").
				AutoRefresh().
				// Issues take their numbers one at a time.
				WithoutCreateAnother()
		}).
		RecordActions(action.NewRecordAction(SendTestIssue{}), action.NewEditAction(), action.NewDeleteAction()).
		// The editor reads the issue through on its View page, and sends it
		// from there.
		ViewHeaderActions(action.NewRecordAction(SendTestIssue{}), action.NewRecordAction(SendIssue{}), action.NewEditAction())
}

// SendTestIssue sends an issue to the editor's own address, to read it as
// the subscribers will, its note greeting the editor. An issue without a
// section has nothing to read yet.
type SendTestIssue struct{}

// Definition shows it as a button, disabled for an issue without a section.
// The mail server may take seconds to answer, while the desk goes on with
// the issue, so it runs in no transaction.
func (SendTestIssue) Definition(d *action.Definition[models.Issue, struct{}]) *action.Definition[models.Issue, struct{}] {
	return d.Label(newsroom.Words.Label("issues.send_test")).
		Button().
		WithoutDatabaseTransactions().
		DisabledFunc(func(issue *models.Issue) bool { return len(issue.Sections.V) == 0 })
}

// Authorize lets the editors, who write the newsletter, send a test.
func (SendTestIssue) Authorize(ctx context.Context, user *models.User, issue *models.Issue) error {
	return policies.SendTestIssue(issue)(ctx, user)
}

// Handle mails the issue to the editor at once, under a subject that marks
// it a test.
func (SendTestIssue) Handle(ctx context.Context, issue *models.Issue, user *models.User, _ struct{}) (*action.Result, error) {
	var firstName string
	if names := strings.Fields(user.Name); len(names) > 0 {
		firstName = names[0]
	}
	email, err := issueEmail(ctx, issue, user.Locale, func(tag models.SubscriberTag) string {
		if tag == models.SubscriberTagFirstName {
			return firstName
		}

		return user.Email
	})
	if err != nil {
		return nil, err
	}
	email.Subject = newsroom.Words.MessageWith(ctx, "issues.test_subject", map[string]string{"subject": issue.Subject})
	if err := mail.To(user).Send(ctx, email); err != nil {
		return nil, err
	}

	return action.Success(newsroom.Words.MessageWith(ctx, "issues.test_sent", map[string]string{"email": user.Email})), nil
}

// SendIssue sends an issue to every subscribed reader of its title, from
// its View page. Its note greets each reader by their own name. The send
// runs on the queue, since the list runs to thousands of readers: the page
// answers at once, and a notification tells the editor how many readers it
// reached. A sent issue no longer changes.
type SendIssue struct{}

// Definition asks the editor to confirm, and keeps an issue without a
// section, which has nothing to read yet, from going out.
func (SendIssue) Definition(d *action.Definition[models.Issue, struct{}]) *action.Definition[models.Issue, struct{}] {
	return d.Label(newsroom.Words.Label("issues.send")).
		RequiresConfirmation().
		ModalDescriptionFunc(func(ctx context.Context, issue *models.Issue) string {
			return newsroom.Words.MessageWith(ctx, "issues.send_description", map[string]string{"number": strconv.Itoa(int(issue.Number))})
		}).
		VisibleFunc(func(issue *models.Issue) bool { return issue.Status != models.IssueStatusSent }).
		DisabledFunc(func(issue *models.Issue) bool { return len(issue.Sections.V) == 0 }).
		Queued()
}

// Authorize lets the editors send an issue that hasn't gone out.
func (SendIssue) Authorize(ctx context.Context, user *models.User, issue *models.Issue) error {
	return policies.SendIssue(issue)(ctx, user)
}

// Handle claims the issue by marking it sent, then queues a job for each
// subscribed reader, which emails them. Of two sends that run at once, both
// of which read the issue unsent, only the one whose update finds it unsent
// mails anyone. The panel runs the send in a transaction, whose commit the
// jobs wait for, and which a failure rolls back with the claim.
func (SendIssue) Handle(ctx context.Context, issue *models.Issue, _ *models.User, _ struct{}) (*action.Result, error) {
	readers, err := model.Query[models.Subscriber]().
		WhereEq("publication_id", issue.PublicationID).
		WhereEq("status", models.SubscriberStatusSubscribed).
		Get(ctx)
	if err != nil {
		return nil, err
	}
	claimed, err := model.Query[models.Issue]().
		WhereEq("id", issue.ID).
		Where("status", "!=", models.IssueStatusSent).
		Update(ctx, db.Values{"status": models.IssueStatusSent, "sent_at": date.Now(ctx).UTC(), "readers": len(readers), "reached": 0})
	if err != nil {
		return nil, err
	}
	if claimed == 0 {
		return nil, auth.Deny(models.Records.Message(ctx, "refusals.issue_sent"))
	}
	if err := model.Refresh(ctx, issue); err != nil {
		return nil, err
	}
	for _, reader := range readers {
		if _, err := queue.Dispatch(ctx, SendIssueEmail{Issue: issue.ID, Reader: reader.ID}); err != nil {
			return nil, err
		}
	}
	return action.Success(newsroom.Words.MessageCount(ctx, "issues.sent_to", len(readers), nil)), nil
}

// SendIssueEmail is one reader's copy of a sent issue. Each reader's is a
// job of its own, so that an address that the mail server refuses fails that
// reader's alone, which an admin retries from the Failed jobs of the
// Operations plugin.
type SendIssueEmail struct {
	Issue  int64 `json:"issue"`
	Reader int64 `json:"reader"`
}

// JobName names the job as The Forge's Rust edition does.
func (SendIssueEmail) JobName() string { return "issues.send-email" }

// Handle emails the issue to the reader. An issue that isn't sent, a draft or
// one whose send rolled back, goes to no reader, and the job fails for good.
func (j SendIssueEmail) Handle(ctx context.Context) error {
	issue, err := model.Query[models.Issue]().Find(ctx, j.Issue)
	if err != nil {
		return err
	}
	if issue.Status != models.IssueStatusSent {
		return queue.Fail(fmt.Errorf("issue #%d hasn't been sent, so it goes to no reader", issue.Number))
	}
	reader, err := model.Query[models.Subscriber]().Find(ctx, j.Reader)
	if err != nil {
		return err
	}
	email, err := issueEmail(ctx, &issue, reader.Locale, reader.MergeTag)
	if err != nil {
		return err
	}

	if err := mail.To(mail.Addr(reader.Email)).Send(ctx, email); err != nil {
		return err
	}
	// The reader has the email, so a count that fails must not send it again.
	if err := countReached(ctx, j.Issue); err != nil {
		laravel.Report(ctx, err)
	}

	return nil
}

// countReached counts one more reader of an issue, and announces each whole
// percent alone, so that a send to thousands of readers broadcasts a hundred
// times.
func countReached(ctx context.Context, key int64) error {
	if _, err := model.Query[models.Issue]().WhereEq("id", key).Increment(ctx, "reached", 1); err != nil {
		return err
	}
	issue, err := model.Query[models.Issue]().With("publication").Find(ctx, key)
	if err != nil {
		return err
	}
	if issue.Reached == nil || issue.Readers == nil || *issue.Readers == 0 {
		return nil
	}
	percent := func(reached int32) int64 { return int64(reached) * 100 / int64(*issue.Readers) }
	if percent(*issue.Reached) == percent(*issue.Reached-1) {
		return nil
	}

	return event.Dispatch(ctx, events.IssueReachedReaders{Publication: issue.Publication.Slug, Issue: issue.ID})
}

// IssueEmail is an issue as a reader receives it: the preheader in the
// reader's language, the editor's note, its merge tags filled in for the
// reader, then what the issue leads with and each section.
type IssueEmail struct {
	Issue     *models.Issue
	Subject   string
	Preheader any
	Intro     template.HTML
	Lead      *IssueLead
}

// IssueLead is what an issue leads with, as its email shows it: a post with
// its excerpt, linked to its page on the website once it's public, or a
// meetup with its time.
type IssueLead struct {
	Title   string
	URL     string
	Summary string
}

// Build returns the issue's message.
func (m IssueEmail) Build() mail.Message {
	return mail.Message{Subject: m.Subject, View: "mails.issue", Data: m}
}

// locale is the reader's language, and value gives each merge tag of the
// note for them.
func issueEmail(ctx context.Context, issue *models.Issue, locale string, value func(models.SubscriberTag) string) (IssueEmail, error) {
	lead, err := issueLead(ctx, issue)
	if err != nil {
		return IssueEmail{}, err
	}
	preheader, err := spatie.ForModel(ctx, issue).GetTranslation(ctx, "preheader", locale, true)
	if err != nil {
		return IssueEmail{}, err
	}
	email := IssueEmail{Issue: issue, Subject: issue.Subject, Preheader: preheader, Lead: lead}
	if issue.Intro == nil {
		return email, nil
	}
	intro, err := richcontent.NewRenderer().
		MergeTagsFunc(func(name string) (string, bool) {
			switch tag := models.SubscriberTag(name); tag {
			case models.SubscriberTagFirstName, models.SubscriberTagEmail:
				return value(tag), true
			}
			return "", false
		}).
		HTML(ctx, *issue.Intro)
	// The renderer sanitized the note and escaped the reader's values.
	email.Intro = template.HTML(intro)

	return email, err
}

// An issue whose post or meetup was deleted leads with nothing.
func issueLead(ctx context.Context, issue *models.Issue) (*IssueLead, error) {
	if issue.LeadType == nil || issue.LeadID == nil {
		return nil, nil
	}
	lead, err := model.FindMorph[models.Leadable](ctx, *issue.LeadType, *issue.LeadID)
	if db.IsNotFound(err) {
		return nil, nil
	}
	if err != nil {
		return nil, err
	}
	switch lead := lead.(type) {
	case *models.Post:
		shown := &IssueLead{Title: lead.Title}
		if lead.Excerpt != nil {
			shown.Summary = *lead.Excerpt
		}
		if lead.IsPublic(date.Now(ctx)) {
			shown.URL, err = postPage(ctx, lead.PublicationID, lead.Slug)
		}
		return shown, err
	case *models.Meetup:
		return &IssueLead{Title: lead.Title, Summary: meetupTime(ctx, lead)}, nil
	}

	return nil, nil
}

// meetupTime is when meetup starts, in the newsletter's time zone.
func meetupTime(_ context.Context, meetup *models.Meetup) string {
	zone, err := time.LoadLocation(sendZone)
	if err != nil {
		return ""
	}

	return meetup.StartsAt.In(zone).Format("Monday 2 January 2006, 15:04")
}

func postPage(ctx context.Context, publication int64, slug string) (string, error) {
	title, err := model.Find[models.Publication](ctx, publication)
	if err != nil {
		return "", err
	}

	return urls.Route(ctx, "posts.show", "publication", title.Slug, "post", slug)
}

// fillStory starts a story that is one of the magazine's posts from the
// post's title, its excerpt and its address: its page on the website once
// it's public, or else where a syndicated post first ran, which the editor
// then rewrites for the newsletter. Only a post of the issue's own title
// fills it.
func fillStory(s *models.StoryBlock) func(ctx context.Context, state *form.State) error {
	return func(ctx context.Context, state *form.State) error {
		picked, ok := state.Get(&s.PostID)
		publication, inTitle := tenancy.Key[int64](ctx)
		if !ok || picked == nil || !inTitle {
			return nil
		}
		post, err := model.Query[models.Post]().WhereEq("id", *picked).WhereEq("publication_id", publication).First(ctx)
		if db.IsNotFound(err) {
			return nil
		}
		if err != nil {
			return err
		}
		address := post.CanonicalURL
		if post.IsPublic(date.Now(ctx)) {
			page, err := postPage(ctx, publication, post.Slug)
			if err != nil {
				return err
			}
			address = &page
		}
		if address != nil {
			state.Set(&s.URL, *address)
		}
		if post.Excerpt != nil {
			state.Set(&s.Summary, *post.Excerpt)
		}
		state.Set(&s.Title, post.Title)

		return nil
	}
}

// An issue pays for itself with one sponsor at most, and a written story is only deleted once confirmed.
func sections(i *models.Issue) *form.Builder {
	return form.NewBuilder(&i.Sections).
		Block(form.NewBuilderBlock(models.IssueSectionHeading, func(h *models.HeadingBlock) []form.Component {
			return []form.Component{form.NewTextInput(&h.Content).Label(newsroom.Words.Label("issues.heading")).HiddenLabel().Required().MaxLength(100)}
		}).Label(newsroom.Words.Label("issues.heading")).Icon(schema.IconHeading2)).
		Block(form.NewBuilderBlock(models.IssueSectionStory, func(s *models.StoryBlock) []form.Component {
			return []form.Component{
				form.NewSelect(&s.PostID).Relationship(&s.Post, "title").Label(newsroom.Words.Label("issues.post")).Searchable().
					HelperText(newsroom.Words.Label("issues.post_help")).
					AfterStateUpdated(fillStory(s)),
				form.NewTextInput(&s.Title).Required().MaxLength(150),
				form.NewTextarea(&s.Summary).Required().Rows(3).MaxLength(500),
				form.NewTextInput(&s.URL).Label(newsroom.Words.Label("issues.url")).Required().URL(),
			}
		}).Label(newsroom.Words.Label("issues.story")).Icon(schema.IconNewspaper)).
		Block(form.NewBuilderBlock(models.IssueSectionSponsor, func(s *models.SponsorBlock) []form.Component {
			return []form.Component{
				form.NewTextInput(&s.Name).Required().MaxLength(100),
				form.NewTextInput(&s.URL).Label(newsroom.Words.Label("issues.url")).Required().URL(),
				form.NewTextarea(&s.Blurb).Required().MaxLength(300).ColumnSpanFull(),
				form.NewFileUpload(&s.Logo).
					Image().
					Disk("public").
					Directory("sponsors").
					Visibility(schema.FileVisibilityPublic).
					MaxSize(1024),
			}
		}).Label(newsroom.Words.Label("issues.sponsor")).Icon(schema.IconBadgeDollarSign).MaxItems(1).Columns(2)).
		BlockIcons().
		AddActionLabel(newsroom.Words.Label("issues.add_section")).
		AddBetween().
		RequiresDeleteConfirmation().
		MaxItems(20).
		Cloneable().
		Collapsed()
}

func nextMondayMorning(context.Context) (*time.Time, error) {
	zone, err := time.LoadLocation(sendZone)
	if err != nil {
		return nil, err
	}
	today := time.Now().In(zone)
	days := (int(time.Monday)-int(today.Weekday())+6)%7 + 1

	return new(time.Date(today.Year(), today.Month(), today.Day()+days, 8, 0, 0, 0, zone)), nil
}

// In the order an issue takes on its way to the readers.
var issueStatuses = []form.SelectOption{
	form.Option(string(models.IssueStatusDraft), models.Records.Label("issues.statuses.draft")),
	form.Option(string(models.IssueStatusScheduled), models.Records.Label("issues.statuses.scheduled")),
	form.Option(string(models.IssueStatusSent), models.Records.Label("issues.statuses.sent")),
}

func issueStatusLabels() []i18n.ValueLabel {
	labels := make([]i18n.ValueLabel, len(issueStatuses))
	for i, status := range issueStatuses {
		labels[i] = table.ValueLabel(status.Value, status.Label)
	}

	return labels
}
