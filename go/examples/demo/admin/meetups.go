package admin

import (
	"context"
	"fmt"
	"math"
	"time"

	"go.laravel.com/db"
	"go.laravel.com/model"
	"go.laravel.com/validation/rule"

	"halogenhq.dev/halogen/action"
	"halogenhq.dev/halogen/form"
	"halogenhq.dev/halogen/schema"
	"halogenhq.dev/halogen/table"

	"demo/models"
	"demo/policies"
)

// Meetups run on Hanoi time, whatever the organiser's own zone.
const meetupZone = "Asia/Ho_Chi_Minh"

var meetupLanguages = []schema.SelectOption{
	form.Option("vi", "Vietnamese"),
	form.Option("en", "English"),
	form.Option("zh", "Chinese"),
	form.Option("ja", "Japanese"),
	form.Option("ko", "Korean"),
	form.Option("fr", "French"),
}

// Meetups is the magazine's talks, workshops and socials, at a venue or
// online, which every title shares and the community team runs.
func Meetups() *Resource[models.Meetup] {
	return panels.NewResource[models.Meetup]().
		WithoutTenantScope().
		GloballySearchableAttributes(func(p *models.Meetup) []any { return []any{&p.Title} }).ModifyGlobalSearchQueryFunc(searchMeetups).GlobalSearchResultDetailsFunc(searchMeetupDetails).
		RecordTitleAttribute(func(m *models.Meetup) *string { return &m.Title }).
		Policy(Policy[models.Meetup]{
			ViewAny: policies.ViewAnyMeetups,
			Create:  policies.CreateMeetup,
			Update:  policies.UpdateMeetup,
			Delete:  policies.DeleteMeetup,
		}).
		Form(func(m *models.Meetup) *form.Form {
			return form.New(
				form.NewTextInput(&m.Title).Required().MaxLength(255).ColumnSpanFull(),
				form.NewToggleButtons(&m.Kind).
					EnumOptions(models.MeetupKinds...).
					Colors(byValue(models.MeetupKinds, models.MeetupKind.Color)).
					Icons(byValue(models.MeetupKinds, models.MeetupKind.Icon)).
					Default(models.MeetupKindTalk).
					Grouped(),
				// Masterclasses are by invitation: the form shows the level but
				// can't choose it.
				form.NewSelect(&m.Level).
					Options(form.Option(string(models.LevelOpen), "Open to all")).
					OptionGroups(
						form.OptionGroup("Hands-on", levelOption(models.LevelBeginner), levelOption(models.LevelIntermediate)),
						form.OptionGroup("Deep dives", levelOption(models.LevelAdvanced), levelOption(models.LevelMasterclass)),
					).
					DisabledOptionsFunc(func(level string) bool { return level == string(models.LevelMasterclass) }),
				form.NewGroup().Columns(2).ColumnSpanFull().Schema(
					// Venues book their rooms by the quarter hour.
					form.NewDateRangePicker(&m.StartsAt, &m.EndsAt).
						Label("When").
						Timezone(meetupZone).
						MinutesStep(15).
						ColumnSpanFull(),
					form.NewDateTimePicker(&m.RegistrationClosesAt).
						Timezone(meetupZone).
						BeforeOrEqual(&m.StartsAt).
						HelperText("Registration closes by the start."),
				),
				form.NewToggle(&m.Online).Default(false),
				form.NewSelect(&m.VenueID).
					Relationship(&m.Venue, "name").
					Label("Venue").
					Preload().
					OptionLabelFunc(func(v *models.Venue) string { return v.Name + " (" + v.City + ")" }).
					// A moderator books a new venue from the meetup with what
					// the night needs, or fixes one's details.
					CreateOptionFormWith(bookingForm).
					EditOptionForm().
					HiddenWhen(form.Field(&m.Online).IsTrue()).
					ProhibitedIf(&m.Online, true).
					// A meetup fills the room it is in, and the organiser
					// can still lower the capacity for a smaller event.
					AfterStateUpdated(fillCapacity(m)),
				form.NewGroup().VisibleWhen(form.Field(&m.Online).IsTrue()).ColumnSpanFull().Schema(
					// The organiser checks the stream answers before sharing
					// its address.
					form.NewCallout("Online meetups are recorded").
						Description("Attendees agree to the recording when they join the stream.").
						Status(schema.StatusInfo).
						FooterActions(action.NewFormAction(TestStream{})),
					form.NewTextInput(&m.StreamURL).
						Label("Stream URL").
						URL().
						StartsWith("https://").
						ValidationAttribute("stream address").
						Required(),
				),
				// The RTMP key is written, never sent back to the browser, and
				// masked in write events.
				form.NewTextInput(&m.StreamKey).
					Password().
					Revealable().
					MaxLength(255).
					VisibleWhen(form.Field(&m.Online).IsTrue().And(form.Field(&m.StreamURL).Filled())).
					ColumnSpanFull(),
				form.NewTextInput(&m.Capacity).MinValue(1).Placeholder("Unlimited"),
				// Sponsors' seats come out of the room's capacity, which an
				// unlimited meetup lacks.
				form.NewTextInput(&m.ReservedSeats).
					MinValue(0).
					LTE(&m.Capacity).
					VisibleWhen(form.Field(&m.Capacity).Filled()),
				// The organiser sees at once when the sponsors' seats leave none
				// for public registration.
				form.NewCallout("Sponsors hold every seat").
					Description("Public registration has no seats left until the capacity grows.").
					Status(schema.StatusWarning).
					VisibleWhen(form.Field(&m.ReservedSeats).GTEField(form.Field(&m.Capacity))).
					ColumnSpanFull(),
				form.NewSelect(&m.Paid).Boolean().Label("Paid entry").Default(false),
				form.NewTextInput(&m.Price).
					Money("VND").
					MinValue(10_000).
					MultipleOf(1_000).
					RequiredWhen(form.Field(&m.Paid).IsTrue()).
					DisabledWhen(form.Field(&m.Paid).IsTrue().Not()).
					ProhibitedUnless(&m.Paid, true),
				form.NewFieldset("Discovery").WithoutBorder().ColumnSpanFull().Schema(
					// Topics read as the website's hashtags: one word each,
					// split as they're typed.
					form.NewTagsInput(&m.Topics).
						Suggestions("rust", "laravel", "react", "postgres", "ai").
						TagPrefix("#").
						SplitKeys(schema.SplitKeySpace, schema.SplitKeyComma).
						Color(schema.ColorInfo).
						MaxItems(6).
						TagRules(rule.AlphaDash, rule.Max(30)),
					form.NewSeparatedTagsInput(&m.Keywords, ",").HelperText("The event page's meta keywords."),
				),
				form.NewSelect(&m.Languages).
					Options(meetupLanguages...).
					Multiple().
					Searchable().
					MinItems(1).
					MaxItems(3).
					// The first language is the one the meetup is held in.
					Reorderable().
					Default([]string{"vi"}),
				form.NewCheckboxList(&m.Audiences).
					EnumOptions(models.Audiences...).
					Descriptions(byValue(models.Audiences, models.Audience.Description)).
					Columns(2).
					BulkToggleable(),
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
					FileAttachmentsVisibility(schema.FileVisibilityPublic).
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
				agenda(m),
			).Columns(2)
		}).
		Table(func(m *models.Meetup) *table.Table {
			return table.New(
				table.NewTextColumn(&m.Title).Sortable().Searchable(),
				table.NewRelationshipTextColumn(&m.Venue, "name").Label("Venue").Sortable().Searchable(),
				table.NewTextColumn(&m.StartsAt).DateTime().Sortable(),
				// Organizers spot the meetups that still lack a programme.
				table.NewExistsIconColumn(&m.AgendaItems).Label("Agenda"),
			).Filters(
				// Two nights in one city share its readers, so an organizer
				// looks around a place before booking it.
				table.NewFormQueryFilter("near", nearForm).
					Label("Near a place").
					QueryFunc(near).
					IndicatorsFunc(func(n *Near) []*table.Indicator {
						return []*table.Indicator{table.NewIndicator(fmt.Sprintf("Within %d km of %v, %v", n.Km, n.Place.Lat, n.Place.Lng)).Removable()}
					}),
			)
		}).
		// Most meetups come back monthly, so an organiser plans the next
		// one from this one: the same meetup a month later, without this
		// month's slides.
		RecordActions(action.NewRecordAction(AddSpeakers{}), action.NewRecordAction(UploadSlides{}), action.NewActionGroup(action.NewEditAction(), nextMonth(), action.NewDeleteAction())).
		ToolbarActions(action.NewBulkAction(AddSpeakersToSelected{}), action.NewDeleteBulkAction())
}

// Near is the "Near a place" filter's input: a pin on the map, and how far
// around it the organizer looks.
type Near struct {
	Place *models.Location `json:"place"`
	Km    int32            `json:"km"`
}

func nearForm(n *Near) *form.Form {
	return form.New(
		form.NewCustomField(&n.Place, "MapPicker").
			Props(MapPickerProps{Center: [2]float64{21.0285, 105.8542}, Zoom: 10}).
			Required(),
		form.NewTextInput(&n.Km).
			Label("Within").
			Required().
			Integer().
			MinValue(1).
			MaxValue(1000).
			Suffix("km").
			HelperText("To each side of the pin, so a corner reaches a little farther."),
	)
}

// The meetups whose venue is in the square that reaches n.Km to each side of
// the place.
func near(query *model.Builder[models.Meetup], _ *models.User, n *Near) *model.Builder[models.Meetup] {
	// A degree of latitude is 111.32 km, and one of longitude narrows toward
	// the poles.
	north := float64(n.Km) / 111.32
	east := north / math.Cos(n.Place.Lat*math.Pi/180)

	return query.HasWhere("venue", func(venues *model.Builder[models.Venue]) *model.Builder[models.Venue] {
		return venues.
			WhereGe("location->lat", n.Place.Lat-north).
			WhereLe("location->lat", n.Place.Lat+north).
			WhereGe("location->lng", n.Place.Lng-east).
			WhereLe("location->lng", n.Place.Lng+east)
	})
}

// Guest speakers have no account. The organisers drag them into the order they take the stage.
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
					Visibility(schema.FileVisibilityPublic).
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

// The slots are records of their own, which the meetup's save writes in order. A slot is three short values, so the
// agenda reads as a running order, one tight row each.
func agenda(m *models.Meetup) *form.Repeater {
	return form.NewHasManyRepeater(&m.AgendaItems).
		Schema(func(a *models.AgendaItem) []form.Component {
			return []form.Component{
				form.NewTextInput(&a.Title).Required().MaxLength(255),
				form.NewTimePicker(&a.StartsAt).Required().MinutesStep(5),
				form.NewTextInput(&a.Minutes).MinValue(5).MaxValue(240),
			}
		}).
		Table(
			form.NewTableColumn("Title").MarkAsRequired(),
			form.NewTableColumn("Starts at").MarkAsRequired().Width("10rem"),
			form.NewTableColumn("Minutes").Width("8rem"),
		).
		Compact().
		Label("Agenda").
		ItemLabel(func(a *models.AgendaItem) *string { return &a.Title }).
		AddActionLabel("Add slot").
		OrderColumn(func(a *models.AgendaItem) *int32 { return &a.Position }).
		MaxItems(12).
		Cloneable().
		ColumnSpanFull()
}

func levelOption(level models.Level) schema.SelectOption {
	return form.Option(string(level), level.Label())
}

// byValue gives each of values what of says of it, keyed as a field's
// colors, icons and descriptions are.
func byValue[E ~string, V any](values []E, of func(E) V) map[string]V {
	keyed := make(map[string]V, len(values))
	for _, value := range values {
		keyed[string(value)] = of(value)
	}

	return keyed
}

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

// Through the create form's validation, hooks and events.
func nextMonth() *action.ReplicateAction {
	later := func(at *time.Time) *time.Time {
		if at == nil {
			return nil
		}
		return new(at.AddDate(0, 1, 0))
	}

	return action.NewReplicateAction().
		Label("Duplicate as next month's meetup").
		ModalDescription("The copy starts a month later, without this meetup's slides and agenda.").
		ExcludedAttributes(func(m *models.Meetup) []any { return []any{&m.Slides, &m.SlideNames} }).
		MutateRecordDataFunc(func(data *form.FormData[models.Meetup], meetup *models.Meetup) {
			copied := data.Record()
			data.Set(&copied.StartsAt, meetup.StartsAt.AddDate(0, 1, 0))
			data.Set(&copied.EndsAt, later(meetup.EndsAt))
			data.Set(&copied.RegistrationClosesAt, later(meetup.RegistrationClosesAt))
		})
}
