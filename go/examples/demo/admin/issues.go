package admin

import (
	"context"
	"time"

	"halogenhq.dev/halogen"
	"halogenhq.dev/halogen/action"
	"halogenhq.dev/halogen/form"
	"halogenhq.dev/halogen/schema"
	"halogenhq.dev/halogen/table"

	"demo/models"
	"demo/policies"
)

// sendZone is the newsletter's time zone, which its send times read in.
const sendZone = "Asia/Ho_Chi_Minh"

// Issues is the newsletter's issues, which the editors compose step by step:
// each step validates before the next opens, and an issue that exists has
// been through them, so its edit page opens any step at once. The readers
// already have a sent issue, so its form no longer changes it.
func Issues() *halogen.Resource[models.Issue, models.User] {
	return halogen.NewResource[models.Issue, models.User]().
		TenantOwnershipRelationship(func(i *models.Issue) *int64 { return &i.PublicationID }).
		RecordTitleAttribute(func(i *models.Issue) *string { return &i.Subject }).
		Policy(halogen.Policy[models.Issue, models.User]{
			ViewAny: policies.ViewAnyIssues,
			Create:  policies.CreateIssue,
			Update:  policies.UpdateIssue,
			Delete:  policies.DeleteIssue,
		}).
		FormLockedFunc(func(_ context.Context, issue *models.Issue) (string, error) {
			if issue.Status == models.IssueStatusSent {
				return "This issue has been sent, so it can't change.", nil
			}
			return "", nil
		}).
		Form(func(i *models.Issue) *form.Form {
			return form.New(form.NewWizard().
				SkippableOn(halogen.OperationEdit).
				Step(form.NewStep("Compose").
					Description("The subject line and the editor's note.").
					Icon("pen-line").
					Schema(
						form.NewTextInput(&i.Number).Required().MinValue(1).Unique().DisabledOn(halogen.OperationEdit),
						form.NewTextInput(&i.Subject).Required().MaxLength(150),
						form.NewTextInput(&i.Preheader).
							MaxLength(150).
							HelperText("The line that email clients show after the subject."),
						// The note greets each reader by name, which the send
						// fills in. Email clients mangle tables, so its
						// toolbar has none.
						form.NewRichEditor(&i.Intro).
							Label("Editor's note").
							ToolbarButtons(
								[]schema.RichEditorTool{schema.RichEditorToolBold, schema.RichEditorToolItalic, schema.RichEditorToolLink},
								[]schema.RichEditorTool{schema.RichEditorToolBulletList, schema.RichEditorToolOrderedList},
								[]schema.RichEditorTool{schema.RichEditorToolMergeTags},
								[]schema.RichEditorTool{schema.RichEditorToolUndo, schema.RichEditorToolRedo},
							).
							MergeTags(
								schema.MergeTag{Name: string(models.SubscriberTagFirstName), Label: "First name"},
								schema.MergeTag{Name: string(models.SubscriberTagEmail), Label: "Email"},
							),
					)).
				Step(form.NewStep("Sections").
					Description("The headings, stories and sponsors, in order.").
					Icon("layout-list").
					Schema(sections(i))).
				Step(form.NewStep("Schedule").
					Description("When the issue goes out.").
					Icon("calendar-clock").
					Schema(
						form.NewCallout("Issues go out on Hanoi time").
							Description("The send time is Asia/Ho_Chi_Minh, whatever your own time zone.").
							Status(halogen.StatusWarning),
						// What the editor checks before scheduling, since a
						// sent issue can't be taken back.
						form.NewUnorderedList(
							"Send a test issue to yourself and read it on a phone.",
							"Check that every story's link opens.",
							"Confirm the sponsor's blurb with them.",
						),
						form.NewToggleButtons(&i.TrackOpens).Boolean().Label("Track opens").Required().Default(false),
						// An issue is sent by the mailing, never by hand: the
						// editor sees where the issue ends up, but can't
						// choose it.
						form.NewRadio(&i.Status).
							Options(form.Option("draft", "Draft"), form.Option("scheduled", "Scheduled"), form.Option("sent", "Sent")).
							DisabledOptionsFunc(func(status string) bool { return status == string(models.IssueStatusSent) }).
							Inline().
							Required().
							Default(models.IssueStatusDraft),
						// The newsletter goes out on Monday mornings.
						form.NewDateTimePicker(&i.SendAt).
							Label("Send at").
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
				table.NewTextColumn(&i.Subject).Searchable().Limit(60),
				table.NewTextColumn(&i.SendAt).Label("Sends").DateTime().Timezone(sendZone).Sortable(),
				table.NewTextColumn(&i.SentAt).Label("Sent").DateTime().Sortable(),
			)
		}).
		RecordActions(action.NewEditAction(), action.NewDeleteAction())
}

// sections is an issue's blocks, in order. An issue pays for itself with one
// sponsor at most, whose logo the email shows beside its blurb. A late story
// goes in where it belongs, between the sections around it, and a written
// story is only deleted once confirmed.
func sections(i *models.Issue) *form.Builder {
	return form.NewBuilder(&i.Sections).
		Block(form.NewBuilderBlock(models.IssueSectionHeading, func(h *models.HeadingBlock) []form.Component {
			return []form.Component{form.NewTextInput(&h.Content).HiddenLabel().Required().MaxLength(100)}
		}).Icon("heading-2")).
		Block(form.NewBuilderBlock(models.IssueSectionStory, func(s *models.StoryBlock) []form.Component {
			return []form.Component{
				form.NewTextInput(&s.Title).Required().MaxLength(150),
				form.NewTextarea(&s.Summary).Required().Rows(3).MaxLength(500),
				form.NewTextInput(&s.URL).Label("URL").Required().URL(),
			}
		}).Icon("newspaper")).
		Block(form.NewBuilderBlock(models.IssueSectionSponsor, func(s *models.SponsorBlock) []form.Component {
			return []form.Component{
				form.NewTextInput(&s.Name).Required().MaxLength(100),
				form.NewTextInput(&s.URL).Label("URL").Required().URL(),
				form.NewTextarea(&s.Blurb).Required().MaxLength(300).ColumnSpanFull(),
				form.NewFileUpload(&s.Logo).
					Image().
					Disk("public").
					Directory("sponsors").
					Visibility(halogen.FileVisibilityPublic).
					MaxSize(1024),
			}
		}).Icon("badge-dollar-sign").MaxItems(1).Columns(2)).
		BlockIcons().
		AddActionLabel("Add a section").
		AddBetween().
		RequiresDeleteConfirmation().
		MaxItems(20).
		Cloneable().
		Collapsed()
}

// nextMondayMorning is 08:00 on the Monday after today, in the newsletter's
// time zone.
func nextMondayMorning(context.Context) (*time.Time, error) {
	zone, err := time.LoadLocation(sendZone)
	if err != nil {
		return nil, err
	}
	today := time.Now().In(zone)
	days := (int(time.Monday)-int(today.Weekday())+6)%7 + 1
	monday := time.Date(today.Year(), today.Month(), today.Day()+days, 8, 0, 0, 0, zone)

	return &monday, nil
}
