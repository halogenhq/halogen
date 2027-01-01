package admin

import (
	"context"
	"fmt"
	"math"
	"strings"
	"time"

	"go.laravel.com/date"
	"go.laravel.com/db"
	"go.laravel.com/lang"
	"go.laravel.com/model"
	"go.laravel.com/validation/rule"

	"halogenhq.dev/halogen/action"
	"halogenhq.dev/halogen/ai"
	"halogenhq.dev/halogen/entries"
	"halogenhq.dev/halogen/form"
	"halogenhq.dev/halogen/i18n"
	"halogenhq.dev/halogen/schema"
	"halogenhq.dev/halogen/table"

	barcodes "github.com/halogenhq/halogen-barcodes/go"
	maps "github.com/halogenhq/halogen-maps/go"
	medialibrary "github.com/halogenhq/halogen-media-library/go"

	"demo/models"
	"demo/policies"
)

// Meetups run on Hanoi time, whatever the organiser's own zone.
const meetupZone = "Asia/Ho_Chi_Minh"

// The languages that meetups are held in, by their codes.
var meetupLanguages = []form.SelectOption{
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
		AI(func(*models.Meetup) *ai.Access { return ai.NewReadAccess() }).
		Policy(Policy[models.Meetup]{
			Owner:     "MeetupPolicy",
			ViewAny:   policies.ViewAnyMeetups,
			Create:    policies.CreateMeetup,
			Update:    policies.UpdateMeetup,
			Delete:    policies.DeleteMeetup,
			Replicate: policies.ReplicateMeetup,
		}).
		Form(func(m *models.Meetup) *form.Form {
			return form.New(
				form.NewFlex().From(schema.ContainerSize3XL).Schema(
					form.NewGroup().Schema(
						form.NewSection("Details").Schema(
							form.NewTextInput(&m.Title).Required().MaxLength(255).Autofocus(),
							form.NewToggleButtons(&m.Kind).
								EnumOptions(models.MeetupKinds...).
								EnumColors(models.MeetupKinds...).
								EnumIcons(models.MeetupKinds...).
								Default(models.MeetupKindTalk).
								Grouped(),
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
								FileAttachmentsVisibility(schema.FileVisibilityPublic),
						),
						form.NewSection("When and where").Columns(2).Schema(
							// Venues book their rooms by the quarter hour, and the
							// registration closes on one too.
							form.NewDateRangePicker(&m.StartsAt, &m.EndsAt).
								Label("When").
								HiddenLabel().
								StartLabel("Starts at").
								EndLabel("Ends at").
								Timezone(meetupZone).
								MinutesStep(15).
								ColumnSpanFull(),
							form.NewDateTimePicker(&m.RegistrationClosesAt).
								Timezone(meetupZone).
								MinutesStep(15).
								BeforeOrEqual(&m.StartsAt).
								HelperText("No later than the start"),
							form.NewToggle(&m.Online).Default(false).ColumnSpanFull(),
							form.NewSelect(&m.VenueID).
								Relationship(&m.Venue, &m.Venue.Name).
								Label("Venue").
								Preload().
								OptionLabelFunc(func(_ context.Context, v *models.Venue) string { return v.Name + " (" + v.City + ")" }).
								// A moderator books a new venue from the meetup with what
								// the night needs, or fixes one's details.
								CreateOptionFormWith(bookingForm).
								EditOptionForm().
								HiddenWhen(form.Field(&m.Online).IsTrue()).
								ProhibitedIf(&m.Online, true).
								// A meetup fills the room it is in, and the organiser
								// can still lower the capacity for a smaller event.
								AfterStateUpdated(fillCapacity(m)).
								ColumnSpanFull(),
							form.NewGroup().VisibleWhen(form.Field(&m.Online).IsTrue()).ColumnSpanFull().Schema(
								// The organiser checks the stream answers before sharing
								// its address.
								form.NewCallout("Online meetups are recorded").
									Description("Attendees agree to the recording when they join the stream").
									Status(schema.StatusInfo).
									FooterActions(action.NewFormAction(TestStream{})),
								form.NewTextInput(&m.StreamURL).
									Label("Stream URL").
									URL().
									StartsWith("https://").
									ValidationAttribute("stream address").
									Required().
									MaxLength(255),
							),
							// The RTMP key is written, never sent back to the browser, and
							// masked in write events.
							form.NewTextInput(&m.StreamKey).
								Password().
								Revealable().
								MaxLength(255).
								VisibleWhen(form.Field(&m.Online).IsTrue().And(form.Field(&m.StreamURL).Filled())).
								ColumnSpanFull(),
						),
						// A running order that arrives by mail needn't be typed again.
						form.NewSection("Programme").HeaderActions(action.NewFormAction(PasteAgenda{})).Schema(
							speakers(m),
							agenda(m),
						),
						form.NewSection("Files").Columns(2).Schema(
							// The event page offers each deck under the name its speaker
							// gave it.
							form.NewFileUpload(&m.Slides).
								Disk("public").
								Directory("slides").
								AcceptedFileTypes("application/pdf").
								MaxSize(20_480).
								StoreFileNamesIn(&m.SlideNames).
								Downloadable().
								Openable(),
							form.NewHidden(&m.SlideNames),
							// The night's photos, which the event page shows after the
							// meetup, in the organiser's order.
							medialibrary.NewMediaUpload(&m.Photos, meetupPhotos()).Label("Photos"),
						),
						// The caretaker signs on the meetup's page. Here an editor
						// clears a signature given by mistake.
						form.NewSection("Room return").
							Description("The venue's caretaker signs once the evening is over").
							HiddenOn(schema.OperationCreate).
							VisibleWhen(form.Field(&m.Online).IsTrue().Not()).
							Schema(RoomReturn().Field(&m.RoomReturn)),
					),
					form.NewGroup().WithoutGrow().Schema(
						form.NewSection("Seats and price").ResponsiveColumns(schema.NewResponsive(2)).Schema(
							form.NewTextInput(&m.Capacity).MinValue(1).Placeholder("Unlimited").ColumnSpanFull(),
							// Sponsors' seats come out of the room's capacity, which an
							// unlimited meetup lacks.
							form.NewTextInput(&m.ReservedSeats).
								MinValue(0).
								Default(0).
								LTE(&m.Capacity).
								VisibleWhen(form.Field(&m.Capacity).Filled()).
								ColumnSpanFull(),
							// The organiser sees at once when the sponsors' seats leave none
							// for public registration.
							form.NewCallout("Sponsors hold every seat").
								Description("Public registration has no seats left until the capacity grows").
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
						),
						form.NewSection("Audience").Schema(
							// Masterclasses are by invitation: the form shows the level but
							// can't choose it.
							form.NewSelect(&m.Level).
								EnumOptions(models.LevelOpen).
								OptionGroups(
									form.NewOptionGroup("Hands-on").EnumOptions(models.LevelBeginner, models.LevelIntermediate),
									form.NewOptionGroup("Deep dives").EnumOptions(models.LevelAdvanced, models.LevelMasterclass),
								).
								DisabledOptionsFunc(func(_ context.Context, level string) bool { return level == string(models.LevelMasterclass) }).
								Default(models.LevelOpen),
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
								Descriptions(descriptionsOf(models.Audiences, models.Audience.Description)).
								BulkToggleable(),
						),
						form.NewSection("Discovery").Schema(
							// The editors' topics in the reader's language, which
							// the list filters by.
							topics().Input(&m.Topics).NewTagsFor(policies.CreateTopics).EmptyMessage("No topics match."),
							// The announcements' hashtags: one word each, split as
							// they're typed.
							form.NewTagsInput(&m.Hashtags).
								Suggestions("rust", "laravel", "react", "postgres", "ai").
								TagPrefix("#").
								SplitKeys(schema.SplitKeySpace, schema.SplitKeyComma).
								Color(schema.ColorInfo).
								MaxItems(6).
								TagRules(rule.AlphaDash, rule.Max(30)),
							form.NewSeparatedTagsInput(&m.Keywords, ","),
						),
					),
				),
			).TableOfContents()
		}).
		Infolist(meetupInfolist).
		Table(meetupTable).
		NavigationBadgeFunc(WeekBadge).
		MutateBeforeSave(closeRegistrationWithTheStart).
		// Most meetups come back monthly, so an organiser plans the next
		// one from this one: the same meetup a month later, without this
		// month's slides.
		RecordActions(action.NewRecordAction(AddSpeakers{}), action.NewRecordAction(UploadSlides{}), action.NewActionGroup(action.NewEditAction(), nextMonth(), action.NewDeleteAction())).
		ViewHeaderActions(action.NewRecordAction(HandBackRoom{})).
		ToolbarActions(action.NewBulkAction(AddSpeakersToSelected{}), action.NewDeleteBulkAction())
}

// Registration closes as long before a meetup as it did, when an organiser
// moves it on the calendar.
func closeRegistrationWithTheStart(_ context.Context, data *form.FormData[models.Meetup], meetup *models.Meetup) error {
	moved := data.Record()
	starts, starting := data.Get(&moved.StartsAt)
	if _, closing := data.Get(&moved.RegistrationClosesAt); !starting || closing || meetup.RegistrationClosesAt == nil {
		return nil
	}
	data.Set(&moved.RegistrationClosesAt, new(meetup.RegistrationClosesAt.Add(starts.Sub(meetup.StartsAt))))

	return nil
}

// WeekBadge returns the badge that counts the meetups of the next seven
// days, which organisers and writers plan around, from today in the panel's
// time zone.
func WeekBadge(ctx context.Context, _ *models.User) (*schema.NavigationBadge, error) {
	zone := i18n.Timezone(ctx)
	today := date.TodayIn(ctx, zone)
	meetups, err := model.Query[models.Meetup]().
		WhereGe("starts_at", today.In(zone).UTC()).
		WhereLt("starts_at", today.AddDays(7).In(zone).UTC()).
		Count(ctx)
	if err != nil || meetups == 0 {
		return nil, err
	}

	return &schema.NavigationBadge{Label: fmt.Sprint(meetups), Tooltip: new(lang.Get(ctx, "Meetups this week"))}, nil
}

// streamAddress is where a streamed meetup is watched, and "" for one in the
// room only.
func streamAddress(m *models.Meetup) string {
	if !m.Online || m.StreamURL == nil {
		return ""
	}

	return *m.StreamURL
}

// The meetup as its organisers read it: what it is and for whom, when on
// Hanoi time and where, and its guest speakers in the order they take the
// stage, as the rows of a running order.
func meetupInfolist(m *models.Meetup) *entries.Infolist {
	return entries.New(
		entries.NewTextEntry(&m.Title).HiddenLabel().Size(schema.TextSizeLG).Weight(schema.FontWeightSemibold).ColumnSpanFull(),
		entries.NewTextEntry(&m.Kind).
			Badge().
			EnumLabels(models.MeetupKinds...).
			EnumColors(models.MeetupKinds...),
		entries.NewTextEntry(&m.Level).EnumLabels(models.Levels...),
		entries.NewTextEntry(&m.StartsAt).Label("Starts").DateTime().DateStyle(schema.DateStyleLong).Timezone(meetupZone),
		entries.NewTextEntry(&m.EndsAt).Label("Ends").Time().Timezone(meetupZone).Placeholder("Open end"),
		entries.NewTextEntry(&m.Venue.Name).Label("Venue").Icon(schema.IconMapPin).Placeholder("Online only").
			PeekFunc(func(v *models.Venue) *entries.Peek {
				return entries.NewPeek(&v.Address, &v.City, &v.Capacity, &v.Phone)
			}),
		entries.NewIconEntry(&m.Online).Boolean().
			Labels(table.ValueLabel(true, "Streamed"), table.ValueLabel(false, "In the room only")),
		entries.NewTextEntry(&m.Capacity).Numeric(0).Placeholder("Unlimited"),
		// The desk prints this page for the room's door, where a guest's phone
		// opens the stream.
		barcodes.NewComputedBarcode(streamAddress).Format(barcodes.QRCode).Label("Watch the stream").WithoutText().
			Entry("stream_code").VisibleFunc(func(m *models.Meetup) bool { return streamAddress(m) != "" }),
		entries.NewProgressEntry(&m.ReservedSeats).Max(&m.Capacity).Thresholds(reservedSeats...),
		topics().Entry("topic_names").Label("Topics").Placeholder("No topics"),
		entries.NewTextEntry(&m.Hashtags).Badge().Placeholder("No hashtags"),
		entries.NewTextEntry(&m.Keywords).Separator(",").Badge().Color(schema.ColorGray).
			Placeholder("No keywords"),
		entries.NewRelatedImageEntry(&m.Photos).Square().Wrap().ColumnSpanFull(),
		// Who took the room back, should the venue ask later what state it was in.
		RoomReturn().Entry(&m.RoomReturn).VisibleFunc((*models.Meetup).HasUsedItsRoom).ColumnSpanFull(),
		// An organiser checks each deck, by its speaker's own name for it,
		// before the event page links to it.
		entries.NewFileEntry(&m.Slides).Disk("public").FileNames(&m.SlideNames).Placeholder("No slides").ColumnSpanFull(),
		entries.NewRepeatableEntry(&m.Speakers).
			Placeholder("No guest speakers").
			Schema(func(s *models.Speaker) []form.Component {
				return []form.Component{
					entries.NewTextEntry(&s.Name).Weight(schema.FontWeightMedium),
					entries.NewTextEntry(&s.Topic),
					entries.NewTextEntry(&s.Minutes).Suffix(" min"),
					entries.NewIconEntry(&s.Keynote).Boolean().
						Labels(table.ValueLabel(true, "Keynote"), table.ValueLabel(false, "Talk")).
						IconOnly(),
				}
			}).
			Table(
				entries.NewTableColumn("Speaker"),
				entries.NewTableColumn("Topic"),
				entries.NewTableColumn("Slot").Alignment(schema.AlignmentEnd).Width("6rem"),
				entries.NewTableColumn("Keynote").HiddenHeaderLabel().Alignment(schema.AlignmentCenter).Width("4rem"),
			).
			ColumnSpanFull(),
	).Columns(2)
}

// The organisers' plan of the coming meetups. A meetup called off shows its
// date in red, with the reason on hover. The bar of the seats that the
// sponsors hold turns amber once they hold half of the room, and red once
// they hold all of it. The audiences show as icons, the topics as
// badges in the reader's language, the hashtags as bullet points that open
// to the whole list, and the event page's keywords as badges. The list
// filters by topic.
func meetupTable(m *models.Meetup) *table.Table {
	return table.New(
		// The night's first photos beside its title, as the event page leads
		// with them.
		table.NewRelatedImageColumn("photos", meetupPhotos()).ImageSize(32).Limit(3).Toggleable(),
		table.NewTextColumn(&m.Title).Sortable().Searchable().CardTitle(),
		table.NewTextColumn(&m.Kind).
			Badge().
			EnumLabels(models.MeetupKinds...).
			Colors(table.ValueColor(models.MeetupKindWorkshop, schema.ColorWarning), table.ValueColor(models.MeetupKindSocial, schema.ColorSuccess)).
			Color(schema.ColorInfo).
			CardBadge(),
		table.NewTextColumn(&m.Venue.Name).Label("Venue").Icon(schema.IconMapPin).Sortable().Searchable().CardMeta(),
		// An organiser checks a streamed meetup's stream from the list,
		// beside the open page, and sees how many of the meetups they plan
		// stream and how many fill a room alone.
		table.NewIconColumn(&m.Online).
			Label("Where").
			TrueIcon(schema.IconVideo).
			FalseIcon(schema.IconMapPin).
			TrueColor(schema.ColorInfo).
			FalseColor(schema.ColorGray).
			Labels(table.ValueLabel(true, "Streamed"), table.ValueLabel(false, "In the room only")).
			IconOnly().
			URLFunc(func(_ context.Context, m *models.Meetup) (string, error) {
				if !m.Online || m.StreamURL == nil {
					return "", nil
				}
				return *m.StreamURL, nil
			}).
			OpenURLInNewTab().
			Summarize(table.NewCount().Icons()).
			ToggleableHiddenByDefault(),
		table.NewTextColumn(&m.StartsAt).
			DateTime().
			Sortable().
			ColorFunc(func(m *models.Meetup) schema.Color {
				if m.CancelledAt == nil {
					return ""
				}
				return schema.ColorDanger
			}).
			IconFunc(func(m *models.Meetup) schema.Icon {
				if m.CancelledAt == nil {
					return ""
				}
				return schema.IconCalendarX
			}).
			TooltipFunc(func(_ context.Context, m *models.Meetup) string {
				if m.CancellationReason == nil {
					return ""
				}
				return *m.CancellationReason
			}).
			CardMeta(),
		table.NewTextColumn(&m.EndsAt).Label("Ends").Time().ToggleableHiddenByDefault(),
		table.NewProgressColumn(&m.ReservedSeats).
			Max(&m.Capacity).
			Thresholds(reservedSeats...).
			DescriptionFunc(func(ctx context.Context, m *models.Meetup) string {
				if m.Capacity != nil {
					return ""
				}
				return lang.Get(ctx, "Unlimited")
			}).
			CardMeta(),
		table.NewTextColumn(&m.Price).Money("VND").Placeholder("Free").ToggleableHiddenByDefault(),
		table.NewTextColumn(&m.Languages).LanguageName().List().LimitList(2).ToggleableHiddenByDefault(),
		// Organizers spot the meetups that still lack a programme.
		table.NewExistsIconColumn(&m.AgendaItems).Label("Agenda"),
		table.NewIconColumn(&m.Audiences).
			Icons(
				table.ValueIcon(models.AudienceBeginners, schema.IconSprout),
				table.ValueIcon(models.AudienceExperts, schema.IconAward),
				table.ValueIcon(models.AudienceStudents, schema.IconGraduationCap),
				table.ValueIcon(models.AudienceTeams, schema.IconUsers),
			).
			Size(schema.IconSizeSM).
			ToggleableHiddenByDefault(),
		topics().Column("topic_names").Label("Topics").ToggleableHiddenByDefault(),
		table.NewTextColumn(&m.Hashtags).Bulleted().LimitList(2).ExpandableLimitedList().ToggleableHiddenByDefault(),
		table.NewTextColumn(&m.Keywords).Separator(",").Badge().ToggleableHiddenByDefault(),
	).Filters(
		// On by default: organisers plan ahead.
		table.NewQueryFilter("upcoming").
			Label("Upcoming").
			Toggle().
			Default().
			Scope(func(query *model.Builder[models.Meetup]) *model.Builder[models.Meetup] {
				return query.WhereGe("starts_at", time.Now())
			}),
		// Two nights in one city share its readers, so an organizer looks
		// around a place before booking it.
		table.NewFormQueryFilter("near", nearForm).
			Label("Near a place").
			QueryFunc(near).
			IndicatorsFunc(func(ctx context.Context, n *Near) []*table.Indicator {
				within := lang.Get(ctx, "Within :km km of :lat, :lng", "km", n.Km, "lat", fmt.Sprint(*n.Latitude), "lng", fmt.Sprint(*n.Longitude))
				return []*table.Indicator{table.NewIndicator(within).Removable()}
			}),
		topics().Filter[models.User]("topics").Label("Topics"),
	).
		// Organisers look up what is on in a city, which the list shows only
		// as the venue's name, and the meetup of a talk on its agenda.
		Searchable(&m.Venue.City, table.NewRelatedSearch(&m.AgendaItems, func(a *models.AgendaItem) *string { return &a.Title })).
		// Organisers spread the nights over the month, and drag one to the
		// day that the venue has free. A workshop and a social, as their
		// titles say, stand out from the talks.
		Calendar(table.NewCalendar(&m.StartsAt).End(&m.EndsAt).Title(&m.Title).Color(schema.CustomColor("chlorine")).ColorFunc(kindColor)).
		// Before they book a venue, they look at which nights of the month it is
		// taken.
		Planner(table.NewPlanner(&m.StartsAt).End(&m.EndsAt).Relationship(&m.Venue, &m.Venue.Name).Title(&m.Title).
			Color(schema.CustomColor("chlorine")).ColorFunc(kindColor).DefaultView(schema.PlannerViewMonth)).
		DefaultSortBy(table.NewNamedSort("next_occurrence", table.SortDirectionAsc).OrderFunc(nextOccurrence))
}

// The talks keep the color of the calendar and the planner.
func kindColor(m *models.Meetup) schema.Color {
	switch m.Kind {
	case models.MeetupKindWorkshop:
		return schema.ColorWarning
	case models.MeetupKindSocial:
		return schema.ColorSuccess
	default:
		return ""
	}
}

// The sponsors' share of a meetup's seats: half of them, or all.
var reservedSeats = []schema.ProgressThreshold{
	table.ProgressThreshold(50, schema.ColorWarning),
	table.ProgressThreshold(100, schema.ColorDanger),
}

// The meetups still to come, the soonest first, then the cancelled ones,
// then those past.
func nextOccurrence(query *model.Builder[models.Meetup], direction table.SortDirection) *model.Builder[models.Meetup] {
	order := " asc"
	if direction == table.SortDirectionDesc {
		order = " desc"
	}

	return query.
		OrderByRaw("starts_at < ?"+order, time.Now()).
		OrderByRaw("cancelled_at is not null" + order).
		OrderByRaw("starts_at" + order)
}

// Near is the "Near a place" filter's input: a pin on the map, and how far
// around it the organizer looks.
type Near struct {
	Latitude  *float64 `json:"latitude"`
	Longitude *float64 `json:"longitude"`
	Km        int32    `json:"km"`
}

func nearForm(n *Near) *form.Form {
	return form.New(
		maps.NewCoordinates(func(n *Near) (latitude, longitude **float64) { return &n.Latitude, &n.Longitude }).
			Center(21.0285, 105.8542).
			Zoom(10).
			Required().
			Picker(n),
		form.NewTextInput(&n.Km).
			Label("Within").
			Required().
			Integer().
			MinValue(1).
			MaxValue(1000).
			Suffix("km").
			HelperText("Measured from the pin"),
	)
}

// The meetups whose venue is in the square that reaches n.Km to each side of
// the place.
func near(_ context.Context, query *model.Builder[models.Meetup], _ *models.User, n *Near) (*model.Builder[models.Meetup], error) {
	// A degree of latitude is 111.32 km, and one of longitude narrows toward
	// the poles.
	north := float64(n.Km) / 111.32
	east := north / math.Cos(*n.Latitude*math.Pi/180)

	return query.HasWhere("venue", func(venues *model.Builder[models.Venue]) *model.Builder[models.Venue] {
		return venues.
			WhereGe("latitude", *n.Latitude-north).
			WhereLe("latitude", *n.Latitude+north).
			WhereGe("longitude", *n.Longitude-east).
			WhereLe("longitude", *n.Longitude+east)
	}), nil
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
					AlphaDash().
					MaxLength(39).
					Prefix("github.com/").
					Distinct(),
				// A social evening has guests and no keynote.
				form.NewToggle(&s.Keynote).HiddenWhen(form.Field(&m.Kind).Eq(models.MeetupKindSocial)),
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
			return []form.Action{action.NewCopyClientAction("Copy email", &s.Email).Label("Copy email").Icon(schema.IconMail)}
		}).
		AddActionLabel("Add speaker").
		MaxItems(8).
		Cloneable().
		Collapsible()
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
		AfterStateUpdated(func(_ context.Context, state *form.State) error {
			moveOverlapping(m, state)
			return extendEnd(m, state)
		})
}

// moveOverlapping moves a slot that starts before the one above it ends to
// that end, up to midnight. A break that the organiser left stays.
func moveOverlapping(m *models.Meetup, state *form.State) {
	const day = 24 * 60
	end := 0
	for _, slot := range state.Items(&m.AgendaItems) {
		at, err := time.Parse(time.TimeOnly, slot.StartsAt)
		if err != nil {
			if at, err = time.Parse("15:04", slot.StartsAt); err != nil {
				continue
			}
		}
		start := at.Hour()*60 + at.Minute()
		if start < end && end < day {
			start = end
			state.Set(&slot.StartsAt, fmt.Sprintf("%02d:%02d:00", start/60, start%60))
		}
		end = start
		if slot.Minutes != nil {
			end += int(*slot.Minutes)
		}
	}
}

// extendEnd moves the end of a meetup whose agenda runs past it, to the
// quarter hour that the venue is booked by.
func extendEnd(m *models.Meetup, state *form.State) error {
	startsAt, ok := state.Get(&m.StartsAt)
	if !ok {
		return nil
	}
	zone, err := time.LoadLocation(meetupZone)
	if err != nil {
		return err
	}
	const quarter = 15 * time.Minute
	day := startsAt.In(zone).Format(time.DateOnly)
	var last time.Time
	for _, slot := range state.Items(&m.AgendaItems) {
		hour, minute, _ := strings.Cut(slot.StartsAt, ":")
		at, err := time.ParseInLocation("2006-01-02 15:04", day+" "+hour+":"+minute[:min(2, len(minute))], zone)
		if err != nil {
			continue
		}
		if slot.Minutes != nil {
			at = at.Add(time.Duration(*slot.Minutes) * time.Minute)
		}
		if at = at.Add(quarter - 1).Truncate(quarter); at.After(last) {
			last = at
		}
	}
	endsAt, _ := state.Get(&m.EndsAt)
	if !last.IsZero() && (endsAt == nil || last.After(*endsAt)) {
		state.Set(&m.EndsAt, new(last.UTC()))
	}

	return nil
}

// byValue gives each of values what of says of it, keyed as a field's
// colors, icons and descriptions are.
func descriptionsOf[E ~string](values []E, of func(E) string) map[string]string {
	descriptions := make(map[string]string, len(values))
	for _, value := range values {
		if description := of(value); description != "" {
			descriptions[string(value)] = description
		}
	}

	return descriptions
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
		ModalDescription("Slides and photos aren't copied").
		CopiedItems(func(m *models.Meetup) []any { return []any{&m.AgendaItems} }).
		ExcludedAttributes(func(m *models.Meetup) []any { return []any{&m.Photos} }).
		MutateRecordDataFunc(func(data *form.FormData[models.Meetup], meetup *models.Meetup) {
			copied := data.Record()
			data.Set(&copied.StartsAt, meetup.StartsAt.AddDate(0, 1, 0))
			data.Set(&copied.EndsAt, later(meetup.EndsAt))
			data.Set(&copied.RegistrationClosesAt, later(meetup.RegistrationClosesAt))
		})
}
