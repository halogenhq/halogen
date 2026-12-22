package admin

import (
	"context"
	"fmt"
	"math"
	"strconv"
	"time"

	"go.laravel.com/date"
	"go.laravel.com/db"
	"go.laravel.com/model"
	"go.laravel.com/validation/rule"

	"halogenhq.dev/halogen/action"
	"halogenhq.dev/halogen/entries"
	"halogenhq.dev/halogen/form"
	"halogenhq.dev/halogen/i18n"
	"halogenhq.dev/halogen/schema"
	"halogenhq.dev/halogen/table"

	medialibrary "github.com/halogenhq/halogen-media-library/go"

	"demo/admin/newsroom"
	"demo/models"
	"demo/policies"
)

// Meetups run on Hanoi time, whatever the organiser's own zone.
const meetupZone = "Asia/Ho_Chi_Minh"

// The languages that meetups are held in, by their codes, named from the
// staff's catalog.
var meetupLanguages = []form.SelectOption{
	languageOption("vi"),
	languageOption("en"),
	languageOption("zh"),
	languageOption("ja"),
	languageOption("ko"),
	languageOption("fr"),
}

func languageOption(code string) form.SelectOption {
	return form.Option(code, models.Records.Label("meetups.languages."+code))
}

// Meetups is the magazine's talks, workshops and socials, at a venue or
// online, which every title shares and the community team runs.
func Meetups() *Resource[models.Meetup] {
	return panels.NewResource[models.Meetup]().
		ModelLabel(newsroom.Words.Label("meetups.model")).
		PluralModelLabel(newsroom.Words.Label("meetups.plural")).
		NavigationLabel(newsroom.Words.Label("meetups.navigation")).
		WithoutTenantScope().
		GloballySearchableAttributes(func(p *models.Meetup) []any { return []any{&p.Title} }).ModifyGlobalSearchQueryFunc(searchMeetups).GlobalSearchResultDetailsFunc(searchMeetupDetails).
		// The list's columns and its calendar use the whole window.
		MaxContentWidth(schema.WidthFull).
		RecordTitleAttribute(func(m *models.Meetup) *string { return &m.Title }).
		Policy(Policy[models.Meetup]{
			Owner:   "MeetupPolicy",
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
					EnumOptions(models.LevelOpen).
					OptionGroups(
						form.NewOptionGroup(models.Records.Label("meetups.level_groups.hands_on")).EnumOptions(models.LevelBeginner, models.LevelIntermediate),
						form.NewOptionGroup(models.Records.Label("meetups.level_groups.deep_dives")).EnumOptions(models.LevelAdvanced, models.LevelMasterclass),
					).
					DisabledOptionsFunc(func(level string) bool { return level == string(models.LevelMasterclass) }),
				form.NewGroup().Columns(2).ColumnSpanFull().Schema(
					// Venues book their rooms by the quarter hour, and the
					// registration closes on one too.
					form.NewDateRangePicker(&m.StartsAt, &m.EndsAt).
						Label(newsroom.Words.Label("meetups.when")).
						StartLabel(newsroom.Words.Label("meetups.starts_at")).
						EndLabel(newsroom.Words.Label("meetups.ends_at")).
						Timezone(meetupZone).
						MinutesStep(15).
						ColumnSpanFull(),
					form.NewDateTimePicker(&m.RegistrationClosesAt).
						Timezone(meetupZone).
						MinutesStep(15).
						BeforeOrEqual(&m.StartsAt).
						HelperText(newsroom.Words.Label("meetups.registration_closes_help")),
				),
				form.NewToggle(&m.Online).Default(false),
				form.NewSelect(&m.VenueID).
					Relationship(&m.Venue, "name").
					Label(newsroom.Words.Label("search.venue")).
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
					AfterStateUpdated(fillCapacity(m)),
				form.NewGroup().VisibleWhen(form.Field(&m.Online).IsTrue()).ColumnSpanFull().Schema(
					// The organiser checks the stream answers before sharing
					// its address.
					form.NewCallout(newsroom.Words.Label("meetups.recorded")).
						Description(newsroom.Words.Label("meetups.recorded_description")).
						Status(schema.StatusInfo).
						FooterActions(action.NewFormAction(TestStream{})),
					form.NewTextInput(&m.StreamURL).
						Label(newsroom.Words.Label("meetups.stream_url")).
						URL().
						StartsWith("https://").
						ValidationAttribute(newsroom.Words.Label("meetups.stream_address")).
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
				form.NewTextInput(&m.Capacity).MinValue(1).Placeholder(newsroom.Words.Label("meetups.unlimited")),
				// Sponsors' seats come out of the room's capacity, which an
				// unlimited meetup lacks.
				form.NewTextInput(&m.ReservedSeats).
					MinValue(0).
					LTE(&m.Capacity).
					VisibleWhen(form.Field(&m.Capacity).Filled()),
				// The organiser sees at once when the sponsors' seats leave none
				// for public registration.
				form.NewCallout(newsroom.Words.Label("meetups.sponsors_hold_all")).
					Description(newsroom.Words.Label("meetups.sponsors_hold_all_description")).
					Status(schema.StatusWarning).
					VisibleWhen(form.Field(&m.ReservedSeats).GTEField(form.Field(&m.Capacity))).
					ColumnSpanFull(),
				form.NewSelect(&m.Paid).Boolean().Label(newsroom.Words.Label("meetups.paid")).Default(false),
				form.NewTextInput(&m.Price).
					Money("VND").
					MinValue(10_000).
					MultipleOf(1_000).
					RequiredWhen(form.Field(&m.Paid).IsTrue()).
					DisabledWhen(form.Field(&m.Paid).IsTrue().Not()).
					ProhibitedUnless(&m.Paid, true),
				form.NewFieldset(newsroom.Words.Label("meetups.discovery")).WithoutBorder().ColumnSpanFull().Schema(
					// The editors' topics in the reader's language, which
					// the list filters by.
					topics().Input(&m.Topics).Label(newsroom.Words.Label("meetups.topics")),
					// The announcements' hashtags: one word each, split as
					// they're typed.
					form.NewTagsInput(&m.Hashtags).
						Suggestions("rust", "laravel", "react", "postgres", "ai").
						TagPrefix("#").
						SplitKeys(schema.SplitKeySpace, schema.SplitKeyComma).
						Color(schema.ColorInfo).
						MaxItems(6).
						TagRules(rule.AlphaDash, rule.Max(30)),
					form.NewSeparatedTagsInput(&m.Keywords, ",").HelperText(newsroom.Words.Label("meetups.keywords_help")),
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
					HelperText(newsroom.Words.Label("meetups.slides_help")).
					ColumnSpanFull(),
				form.NewHidden(&m.SlideNames),
				// The night's photos, which the event page shows after the
				// meetup, in the organiser's order.
				medialibrary.NewMediaUpload(&m.Photos, meetupPhotos()).Label(newsroom.Words.Label("meetups.photos")).ColumnSpanFull(),
				speakers(m),
				agenda(m),
			).Columns(2)
		}).
		Infolist(meetupInfolist).
		Table(meetupTable).
		NavigationBadgeFunc(WeekBadge(newsroom.Words.Label("meetups.this_week"))).
		MutateBeforeSave(closeRegistrationWithTheStart).
		// Most meetups come back monthly, so an organiser plans the next
		// one from this one: the same meetup a month later, without this
		// month's slides.
		RecordActions(action.NewRecordAction(AddSpeakers{}), action.NewRecordAction(UploadSlides{}), action.NewActionGroup(action.NewEditAction(), nextMonth(), action.NewDeleteAction())).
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
// time zone, with tooltip, which each panel words in its own language: words,
// or a catalog's label.
func WeekBadge[T i18n.Words](tooltip T) func(ctx context.Context, user *models.User) (*schema.NavigationBadge, error) {
	return func(ctx context.Context, _ *models.User) (*schema.NavigationBadge, error) {
		var words string
		switch tooltip := any(tooltip).(type) {
		case i18n.Label:
			words = tooltip.Message(ctx)
		case string:
			words = tooltip
		}
		return weekBadge(ctx, words)
	}
}

func weekBadge(ctx context.Context, tooltip string) (*schema.NavigationBadge, error) {
	zone := i18n.Timezone(ctx)
	today := date.TodayIn(ctx, zone)
	meetups, err := model.Query[models.Meetup]().
		WhereGe("starts_at", today.In(zone).UTC()).
		WhereLt("starts_at", today.AddDays(7).In(zone).UTC()).
		Count(ctx)
	if err != nil || meetups == 0 {
		return nil, err
	}

	return &schema.NavigationBadge{Label: fmt.Sprint(meetups), Tooltip: &tooltip}, nil
}

// The meetup as its organisers read it: what it is and for whom, when on
// Hanoi time and where, and its guest speakers in the order they take the
// stage, as the rows of a running order.
func meetupInfolist(m *models.Meetup) *entries.Infolist {
	return entries.New(
		entries.NewTextEntry(&m.Title).HiddenLabel().Size(schema.TextSizeLG).Weight(schema.FontWeightSemibold).ColumnSpanFull(),
		entries.NewTextEntry(&m.Kind).
			Badge().
			Labels(labelsOf(models.MeetupKinds, models.MeetupKind.Label)...).
			Colors(colorsOf(models.MeetupKinds, models.MeetupKind.Color)...),
		entries.NewTextEntry(&m.Level).Labels(labelsOf(models.Levels, models.Level.Label)...),
		entries.NewTextEntry(&m.StartsAt).Label(newsroom.Words.Label("meetups.starts")).DateTime().DateStyle(schema.DateStyleLong).Timezone(meetupZone),
		entries.NewTextEntry(&m.EndsAt).Label(newsroom.Words.Label("meetups.ends")).Time().Timezone(meetupZone).Placeholder(newsroom.Words.Label("meetups.open_end")),
		entries.NewRelationshipTextEntry(&m.Venue, "name").Label(newsroom.Words.Label("search.venue")).Icon(schema.IconMapPin).Placeholder(newsroom.Words.Label("meetups.online_only")).
			PeekFunc(func(v *models.Venue) *entries.Peek {
				return entries.NewPeek(&v.Address, &v.City, &v.Capacity, &v.Phone)
			}),
		entries.NewIconEntry(&m.Online).Boolean().
			Labels(table.ValueLabel(true, newsroom.Words.Label("meetups.streamed")), table.ValueLabel(false, newsroom.Words.Label("meetups.in_the_room_only"))),
		entries.NewTextEntry(&m.Capacity).Numeric(0).Placeholder(newsroom.Words.Label("meetups.unlimited")),
		entries.NewProgressEntry(&m.ReservedSeats).Max(&m.Capacity).Thresholds(reservedSeats...),
		topics().Entry("topic_names").Label(newsroom.Words.Label("meetups.topics")).Placeholder(newsroom.Words.Label("meetups.no_topics")),
		entries.NewTextEntry(&m.Hashtags).Badge().Placeholder(newsroom.Words.Label("meetups.no_hashtags")),
		entries.NewTextEntry(&m.Keywords).Separator(",").Badge().Color(schema.ColorGray).
			Placeholder(newsroom.Words.Label("meetups.no_keywords")),
		medialibrary.NewMediaThumbnailsEntry(&m.Photos).Label(newsroom.Words.Label("meetups.photos")).ColumnSpanFull(),
		entries.NewRepeatableEntry(&m.Speakers).
			Placeholder(newsroom.Words.Label("meetups.no_speakers")).
			Schema(func(s *models.Speaker) []form.Component {
				return []form.Component{
					entries.NewTextEntry(&s.Name).Weight(schema.FontWeightMedium),
					entries.NewTextEntry(&s.Topic),
					entries.NewTextEntry(&s.Minutes).Suffix(newsroom.Words.Label("meetups.minutes_suffix")),
					entries.NewIconEntry(&s.Keynote).Boolean().
						Labels(table.ValueLabel(true, newsroom.Words.Label("meetups.keynote")), table.ValueLabel(false, newsroom.Words.Label("meetups.talk"))).
						IconOnly(),
				}
			}).
			Table(
				entries.NewTableColumn(newsroom.Words.Label("meetups.speaker")),
				entries.NewTableColumn(newsroom.Words.Label("meetups.speaker_topic")),
				entries.NewTableColumn(newsroom.Words.Label("meetups.slot")).Alignment(schema.AlignmentEnd).Width("6rem"),
				entries.NewTableColumn(newsroom.Words.Label("meetups.keynote")).HiddenHeaderLabel().Alignment(schema.AlignmentCenter).Width("4rem"),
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
		medialibrary.NewMediaThumbnailsColumn("thumbnails", thumbnails()).Label(newsroom.Words.Label("meetups.photos")).Toggleable(),
		table.NewTextColumn(&m.Title).Sortable().Searchable().CardTitle(),
		table.NewTextColumn(&m.Kind).
			Badge().
			Labels(labelsOf(models.MeetupKinds, models.MeetupKind.Label)...).
			Colors(table.ValueColor(models.MeetupKindWorkshop, schema.ColorWarning), table.ValueColor(models.MeetupKindSocial, schema.ColorSuccess)).
			Color(schema.ColorInfo).
			CardBadge(),
		table.NewRelationshipTextColumn(&m.Venue, "name").Label(newsroom.Words.Label("search.venue")).Icon(schema.IconMapPin).Sortable().Searchable().CardMeta(),
		// An organiser checks a streamed meetup's stream from the list,
		// beside the open page, and sees how many of the meetups they plan
		// stream and how many fill a room alone.
		table.NewIconColumn(&m.Online).
			Label(newsroom.Words.Label("meetups.where")).
			TrueIcon(schema.IconVideo).
			FalseIcon(schema.IconMapPin).
			TrueColor(schema.ColorInfo).
			FalseColor(schema.ColorGray).
			Labels(table.ValueLabel(true, newsroom.Words.Label("meetups.streamed")), table.ValueLabel(false, newsroom.Words.Label("meetups.in_the_room_only"))).
			IconOnly().
			URLFunc(func(m *models.Meetup) string {
				if !m.Online || m.StreamURL == nil {
					return ""
				}
				return *m.StreamURL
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
		table.NewTextColumn(&m.EndsAt).Label(newsroom.Words.Label("meetups.ends")).Time().ToggleableHiddenByDefault(),
		table.NewProgressColumn(&m.ReservedSeats).
			Max(&m.Capacity).
			Thresholds(reservedSeats...).
			DescriptionFunc(func(ctx context.Context, m *models.Meetup) string {
				if m.Capacity != nil {
					return ""
				}
				return newsroom.Words.Message(ctx, "meetups.unlimited")
			}).
			CardMeta(),
		table.NewTextColumn(&m.Price).Money("VND").Placeholder(newsroom.Words.Label("meetups.free")).ToggleableHiddenByDefault(),
		table.NewTextColumn(&m.Languages).LanguageName().List().LimitList(2).ToggleableHiddenByDefault(),
		// Organizers spot the meetups that still lack a programme.
		table.NewExistsIconColumn(&m.AgendaItems).Label(newsroom.Words.Label("meetups.agenda")),
		table.NewIconColumn(&m.Audiences).
			Icons(
				table.ValueIcon(models.AudienceBeginners, schema.IconSprout),
				table.ValueIcon(models.AudienceExperts, schema.IconAward),
				table.ValueIcon(models.AudienceStudents, schema.IconGraduationCap),
				table.ValueIcon(models.AudienceTeams, schema.IconUsers),
			).
			Size(schema.IconSizeSM).
			ToggleableHiddenByDefault(),
		topics().Column("topic_names").Label(newsroom.Words.Label("meetups.topics")).Toggleable(),
		table.NewTextColumn(&m.Hashtags).Bulleted().LimitList(2).ExpandableLimitedList().ToggleableHiddenByDefault(),
		table.NewTextColumn(&m.Keywords).Separator(",").Badge().ToggleableHiddenByDefault(),
	).Filters(
		// On by default: organisers plan ahead.
		table.NewQueryFilter("upcoming").
			Label(newsroom.Words.Label("meetups.upcoming")).
			Toggle().
			Default().
			QueryFunc(func(_ context.Context, query *model.Builder[models.Meetup], _ *models.User) *model.Builder[models.Meetup] {
				return query.WhereGe("starts_at", time.Now())
			}),
		// Two nights in one city share its readers, so an organizer looks
		// around a place before booking it.
		table.NewFormQueryFilter("near", nearForm).
			Label(newsroom.Words.Label("meetups.near")).
			QueryFunc(near).
			IndicatorsFunc(func(ctx context.Context, n *Near) []*table.Indicator {
				within := newsroom.Words.MessageWith(ctx, "meetups.within_km", map[string]string{
					"km": strconv.Itoa(int(n.Km)), "lat": fmt.Sprint(n.Place.Lat), "lng": fmt.Sprint(n.Place.Lng),
				})
				return []*table.Indicator{table.NewIndicator(within).Removable()}
			}),
		topics().Filter[models.User]("topics").Label(newsroom.Words.Label("meetups.topics")),
	).
		// Organisers look up what is on in a city, which the list shows only
		// as the venue's name, and the meetup of a talk on its agenda.
		Searchable(table.NewRelatedSearch(&m.Venue, "city"), table.NewRelatedSearch(&m.AgendaItems, "title")).
		// Organisers spread the nights over the month, and drag one to the
		// day that the venue has free.
		Calendar(table.NewCalendar(&m.StartsAt).End(&m.EndsAt).Title(&m.Title)).
		DefaultSortBy(table.NewNamedSort("next_occurrence", table.SortDirectionAsc).QueryFunc(nextOccurrence))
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
	Place *models.Location `json:"place"`
	Km    int32            `json:"km"`
}

func nearForm(n *Near) *form.Form {
	return form.New(
		form.NewCustomField(&n.Place, "MapPicker").
			Props(MapPickerAt([2]float64{21.0285, 105.8542}, 10)).
			Required(),
		form.NewTextInput(&n.Km).
			Label(newsroom.Words.Label("meetups.within")).
			Required().
			Integer().
			MinValue(1).
			MaxValue(1000).
			Suffix("km").
			HelperText(newsroom.Words.Label("meetups.within_help")),
	)
}

// The meetups whose venue is in the square that reaches n.Km to each side of
// the place.
func near(_ context.Context, query *model.Builder[models.Meetup], _ *models.User, n *Near) *model.Builder[models.Meetup] {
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
					ValidationAttribute(newsroom.Words.Label("meetups.github_account")).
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
			return []form.Action{action.NewCopyClientAction("Copy email", &s.Email).Label(newsroom.Words.Label("meetups.copy_email")).Icon(schema.IconMail)}
		}).
		AddActionLabel(newsroom.Words.Label("meetups.add_speaker")).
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
			form.NewTableColumn(newsroom.Words.Label("meetups.title")).MarkAsRequired(),
			form.NewTableColumn(newsroom.Words.Label("meetups.starts_at")).MarkAsRequired().Width("10rem"),
			form.NewTableColumn(newsroom.Words.Label("meetups.minutes")).Width("8rem"),
		).
		Compact().
		Label(newsroom.Words.Label("meetups.agenda")).
		ItemLabel(func(a *models.AgendaItem) *string { return &a.Title }).
		AddActionLabel(newsroom.Words.Label("meetups.add_slot")).
		OrderColumn(func(a *models.AgendaItem) *int32 { return &a.Position }).
		MaxItems(12).
		Cloneable().
		ColumnSpanFull()
}

// labelsOf gives each of values its label, as a column or an entry shows it.
func labelsOf[E ~string](values []E, label func(E) i18n.Label) []i18n.ValueLabel {
	labels := make([]i18n.ValueLabel, 0, len(values))
	for _, value := range values {
		labels = append(labels, table.ValueLabel(value, label(value)))
	}

	return labels
}

// colorsOf gives each of values its color, as a column or an entry shows it.
func colorsOf[E ~string](values []E, color func(E) schema.Color) []schema.ValueColor {
	colors := make([]schema.ValueColor, 0, len(values))
	for _, value := range values {
		colors = append(colors, table.ValueColor(value, color(value)))
	}

	return colors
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
		Label(newsroom.Words.Label("meetups.duplicate_next_month")).
		ModalDescription(newsroom.Words.Label("meetups.duplicate_next_month_description")).
		ExcludedAttributes(func(m *models.Meetup) []any { return []any{&m.Slides, &m.SlideNames, &m.Photos} }).
		MutateRecordDataFunc(func(data *form.FormData[models.Meetup], meetup *models.Meetup) {
			copied := data.Record()
			data.Set(&copied.StartsAt, meetup.StartsAt.AddDate(0, 1, 0))
			data.Set(&copied.EndsAt, later(meetup.EndsAt))
			data.Set(&copied.RegistrationClosesAt, later(meetup.RegistrationClosesAt))
		})
}
