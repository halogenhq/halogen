package admin

import (
	"context"
	"time"

	"go.laravel.com/db"
	"go.laravel.com/model"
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
		GloballySearchableAttributes(func(p *models.Meetup) []any { return []any{&p.Title} }).ModifyGlobalSearchQueryFunc(searchMeetups).GlobalSearchResultDetailsFunc(searchMeetupDetails).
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
				form.NewSelect(&m.VenueID).
					Relationship(&m.Venue, "name").
					Label("Venue").
					Preload().
					OptionLabelFunc(func(v *models.Venue) string { return v.Name + " (" + v.City + ")" }).
					// A moderator books a new venue, or fixes one's details,
					// from the meetup.
					CreateOptionForm().
					EditOptionForm().
					// A meetup fills the room it is in, and the organiser
					// can still lower the capacity for a smaller event.
					AfterStateUpdated(fillCapacity(m)),
				form.NewTextInput(&m.Capacity).MinValue(1).Placeholder("Unlimited"),
				// The website shows the blurb, so its images keep their public
				// URLs, and it links the chapter's calendar feed for
				// subscribers' calendar apps.
				form.NewRichEditor(&m.Description).
					ToolbarButtons(
						[]schema.RichEditorTool{schema.RichEditorToolBold, schema.RichEditorToolItalic, schema.RichEditorToolLink},
						[]schema.RichEditorTool{schema.RichEditorToolBulletList},
						[]schema.RichEditorTool{schema.RichEditorToolAttachFiles},
					).
					LinkProtocols("webcal").
					FileAttachmentsDisk("public").
					FileAttachmentsDirectory("meetups").
					FileAttachmentsVisibility(halogen.FileVisibilityPublic).
					ColumnSpanFull(),
				// The event page offers each deck under the name its speaker
				// gave it.
				form.NewFileUpload(&m.Slides).
					Disk("public").
					Directory("slides").
					AcceptedFileTypes("application/pdf").
					MaxSize(20_480).
					StoreFileNamesIn(&m.SlideNames).
					Downloadable().
					HelperText("The speakers' decks, after the meetup.").
					ColumnSpanFull(),
				form.NewHidden(&m.SlideNames),
				speakers(m),
			).Columns(2)
		}).
		Table(func(m *models.Meetup) *table.Table {
			return table.New(
				table.NewTextColumn(&m.Title).Sortable().Searchable(),
				table.NewTextColumn(&m.StartsAt).DateTime().Timezone(meetupZone).Sortable(),
			)
		}).
		// Most meetups come back monthly, so an organiser plans the next
		// one from this one: the same meetup a month later, without this
		// month's slides.
		RecordActions(action.NewRecordAction(UploadSlides{}), action.NewActionGroup(action.NewEditAction(), nextMonth(), action.NewDeleteAction())).
		ToolbarActions(action.NewBulkAction(AddSpeakersToSelected{}), action.NewDeleteBulkAction())
}

// speakers is a meetup's guest speakers, who have no account; a keynote
// speaker leaves an email. No two speakers share a GitHub account, and the
// event page shows each one's headshot. The organisers drag the speakers into
// the order they take the stage, which their numbers show, and copy a
// keynote speaker's email to write to them about the night.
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
				form.NewFileUpload(&s.Headshot).
					Avatar().
					Disk("public").
					Directory("speakers").
					Visibility(halogen.FileVisibilityPublic).
					MaxSize(1024),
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

// fillCapacity fills the meetup's capacity with its venue's, once the
// organiser chooses one.
func fillCapacity(m *models.Meetup) func(ctx context.Context, state *form.State) error {
	return func(ctx context.Context, state *form.State) error {
		venue, ok := state.Get(&m.VenueID)
		if !ok || venue == nil {
			return nil
		}
		room, err := model.Find[models.Venue](ctx, *venue)
		switch {
		case db.IsNotFound(err):
			return nil
		case err != nil:
			return err
		}
		state.Set(&m.Capacity, &room.Capacity)

		return nil
	}
}

// nextMonth copies a meetup a month later, through the create form's
// validation, hooks and events.
func nextMonth() *action.ReplicateAction {
	later := func(at *time.Time) *time.Time {
		if at == nil {
			return nil
		}
		next := at.AddDate(0, 1, 0)
		return &next
	}

	return action.NewReplicateAction().
		Label("Duplicate as next month's meetup").
		ModalDescription("The copy starts a month later, without this meetup's slides and agenda.").
		ExcludedAttributes(func(m *models.Meetup) []any { return []any{&m.Slides, &m.SlideNames} }).
		MutateRecordDataFunc(func(data *halogen.FormData[models.Meetup], meetup *models.Meetup) {
			copied := data.Record()
			data.Set(&copied.StartsAt, meetup.StartsAt.AddDate(0, 1, 0))
			data.Set(&copied.EndsAt, later(meetup.EndsAt))
			data.Set(&copied.RegistrationClosesAt, later(meetup.RegistrationClosesAt))
		})
}
