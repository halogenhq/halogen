package admin

import (
	"go.laravel.com/validation/rule"

	"halogenhq.dev/halogen"
	"halogenhq.dev/halogen/action"
	"halogenhq.dev/halogen/form"
	"halogenhq.dev/halogen/schema"
	"halogenhq.dev/halogen/table"

	"demo/models"
	"demo/policies"
)

// meetupZone is the chapter's city: meetups run on Hanoi time, whatever the
// organiser's own zone.
const meetupZone = "Asia/Ho_Chi_Minh"

// Meetups is the magazine's talks, workshops and socials, at a venue or
// online, which every title shares and the community team runs.
func Meetups() *halogen.Resource[models.Meetup, models.User] {
	return halogen.NewResource[models.Meetup, models.User]().
		WithoutTenantScope().
		RecordTitleAttribute(func(m *models.Meetup) *string { return &m.Title }).
		Policy(halogen.Policy[models.Meetup, models.User]{
			ViewAny: policies.ViewAnyMeetups,
			Create:  policies.CreateMeetup,
			Update:  policies.UpdateMeetup,
			Delete:  policies.DeleteMeetup,
		}).
		Form(func(m *models.Meetup) *form.Form {
			return form.New(
				form.NewTextInput(&m.Title).Required().MaxLength(255).ColumnSpanFull(),
				form.NewToggleButtons(&m.Kind).
					Options(form.Option("talk", "Talk"), form.Option("workshop", "Workshop"), form.Option("social", "Social")).
					Default(models.MeetupKindTalk).
					Grouped(),
				// Venues book their rooms by the quarter hour.
				form.NewDateRangePicker(&m.StartsAt, &m.EndsAt).
					Label("When").
					Timezone(meetupZone).
					MinutesStep(15).
					ColumnSpanFull(),
				form.NewToggle(&m.Online).Default(false),
				form.NewSelect(&m.VenueID).Relationship(&m.Venue, "name").Label("Venue").Preload(),
				form.NewTextInput(&m.Capacity).MinValue(1).Placeholder("Unlimited"),
				// The website shows the blurb, and links the chapter's
				// calendar feed for subscribers' calendar apps.
				form.NewRichEditor(&m.Description).
					ToolbarButtons(
						[]schema.RichEditorTool{schema.RichEditorToolBold, schema.RichEditorToolItalic, schema.RichEditorToolLink},
						[]schema.RichEditorTool{schema.RichEditorToolBulletList},
						[]schema.RichEditorTool{schema.RichEditorToolAttachFiles},
					).
					LinkProtocols("webcal").
					FileAttachmentsDisk("public").
					FileAttachmentsDirectory("meetups").
					ColumnSpanFull(),
				speakers(m),
			).Columns(2)
		}).
		Table(func(m *models.Meetup) *table.Table {
			return table.New(
				table.NewTextColumn(&m.Title).Sortable().Searchable(),
				table.NewTextColumn(&m.StartsAt).DateTime().Timezone(meetupZone).Sortable(),
			)
		}).
		RecordActions(action.NewEditAction(), action.NewDeleteAction())
}

// speakers is a meetup's guest speakers, who have no account; a keynote
// speaker leaves an email. No two speakers share a GitHub account. The
// organisers drag the speakers into the order they take the stage, which
// their numbers show, and copy a keynote speaker's email to write to them
// about the night.
func speakers(m *models.Meetup) *form.Repeater {
	return form.NewRepeater(&m.Speakers).
		Schema(func(s *models.Speaker) []form.Component {
			return []form.Component{
				form.NewTextInput(&s.Name).Required().MaxLength(100),
				form.NewTextInput(&s.Topic).Required().MaxLength(255),
				form.NewTextInput(&s.Minutes).Required().MinValue(5).MaxValue(120),
				form.NewTextInput(&s.GitHub).
					Label("GitHub").
					ValidationAttribute("GitHub account").
					Rules(rule.AlphaDash).
					MaxLength(39).
					Prefix("github.com/").
					Distinct(),
				form.NewToggle(&s.Keynote),
				form.NewTextInput(&s.Email).Email().RequiredIfAccepted(&s.Keynote),
			}
		}).
		Columns(2).
		ItemLabel(func(s *models.Speaker) *string { return &s.Name }).
		ItemNumbers().
		ExtraItemActions(func(s *models.Speaker) []form.Action {
			return []form.Action{action.NewCopyClientAction("Copy email", &s.Email)}
		}).
		AddActionLabel("Add speaker").
		MaxItems(8).
		Cloneable().
		Collapsible().
		ColumnSpanFull()
}
