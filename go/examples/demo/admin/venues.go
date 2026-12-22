package admin

import (
	"context"
	"strconv"

	"halogenhq.dev/halogen"
	"halogenhq.dev/halogen/action"
	"halogenhq.dev/halogen/entries"
	"halogenhq.dev/halogen/form"
	"halogenhq.dev/halogen/i18n"
	"halogenhq.dev/halogen/schema"
	"halogenhq.dev/halogen/table"
	"halogenhq.dev/halogen/widgets"

	"demo/admin/newsroom"
	"demo/models"
	"demo/policies"
)

// Venues is the places where the magazine holds its meetups, which every
// title shares, and whose View page tells organisers the logistics of the
// night. It leads to meetups, the resource of the nights held around one.
func Venues(meetups *Resource[models.Meetup]) *Resource[models.Venue] {
	return panels.NewResource[models.Venue]().
		ModelLabel(newsroom.Words.Label("venues.model")).
		PluralModelLabel(newsroom.Words.Label("venues.plural")).
		NavigationLabel(newsroom.Words.Label("venues.navigation")).
		WithoutTenantScope().
		GloballySearchableAttributes(func(p *models.Venue) []any { return []any{&p.Name, &p.City} }).
		RecordTitleAttribute(func(v *models.Venue) *string { return &v.Name }).
		Policy(Policy[models.Venue]{
			Owner:   "VenuePolicy",
			ViewAny: policies.ViewAnyVenues,
			View:    policies.ViewVenue,
			Create:  policies.CreateVenue,
			Update:  policies.UpdateVenue,
			Delete:  policies.DeleteVenue,
		}).
		Form(venueForm).
		// A venue's page is mostly about the meetups held there, so their
		// list comes with the page.
		RelationManagers(venueMeetups().Eager()).
		Infolist(func(v *models.Venue) *entries.Infolist {
			// The address beside the capacity, and the city beside its
			// country: an entry spans both columns unless it takes one.
			return entries.New(
				entries.NewTextEntry(&v.Address).InlineLabel().Icon(schema.IconMapPin).ColumnSpan(1),
				entries.NewTextEntry(&v.Capacity).InlineLabel().Numeric(0).Suffix(newsroom.Words.Label("venues.seats_suffix")).Alignment(schema.AlignmentEnd).ColumnSpan(1),
				entries.NewTextEntry(&v.City).ColumnSpan(1),
				entries.NewTextEntry(&v.CountryCode).Label(newsroom.Words.Label("venues.country")).CountryName().ColumnSpan(1),
				entries.NewTextEntry(&v.Phone).Placeholder(newsroom.Words.Label("venues.no_phone")),
				entries.NewImageEntry(&v.Photos).
					Alt(newsroom.Words.Label("venues.photo")).
					Disk("public").
					Stacked().
					Limit(4).
					Size(96).
					Placeholder(newsroom.Words.Label("venues.no_photos")).
					ColumnSpanFull(),
				entries.NewKeyValueEntry(&v.Details).
					VisibleFor(policies.ViewVenueDetails).
					KeyLabel(newsroom.Words.Label("venues.detail")).
					ValueLabel(newsroom.Words.Label("venues.value")).
					ColumnSpanFull(),
				entries.NewCustomEntry(&v.Location, "LocationEntry").
					Props(LocationAt(16)).
					ColumnSpanFull(),
				// How busy a venue is, counted by the query that finds it.
				entries.NewCountTextEntry(&v.Meetups).Label(newsroom.Words.Label("venues.meetups_booked")).Numeric(0).ColumnSpan(1),
				// The months when it is busy, which an organizer plans around.
				entries.NewSparklineEntry(&v.Meetups, "starts_at").Per(schema.IntervalMonth).Last(12).Label(newsroom.Words.Label("venues.meetups_per_month")).ColumnSpan(1),
				entries.NewRelationshipRepeatableEntry(&v.Meetups).
					Label(newsroom.Words.Label("venues.meetups")).
					Placeholder(newsroom.Words.Label("venues.no_meetups")).
					Grid(2).
					Schema(func(m *models.Meetup) []form.Component {
						return []form.Component{
							entries.NewTextEntry(&m.Title).HiddenLabel(),
							entries.NewTextEntry(&m.StartsAt).Label(newsroom.Words.Label("venues.starts")).DateTime(),
							entries.NewTextEntry(&m.EndsAt).Label(newsroom.Words.Label("venues.ends")).Time().Placeholder(newsroom.Words.Label("venues.open_end")),
							entries.NewTextEntry(&m.Price).Label(newsroom.Words.Label("venues.entry")).Money("VND").Placeholder(newsroom.Words.Label("venues.free")),
						}
					}).
					ColumnSpanFull(),
			).Columns(2)
		}).
		// The venues show as cards: their photos, then their name and city
		// beside their seats from the smallest container up. The meetups'
		// venues stay a few dozen, which an organiser sorts and searches in
		// the browser while planning.
		Table(func(v *models.Venue) *table.Table {
			return table.New().
				ColumnsLayout(
					table.NewImageColumn(&v.Photos).
						Decorative().
						Disk("public").
						Visibility(schema.FileVisibilityPublic).
						Stacked().
						Limit(3),
					table.NewSplit(
						table.NewStack(
							table.NewTextColumn(&v.Name).Weight(schema.FontWeightSemibold).Sortable().Searchable(),
							table.NewTextColumn(&v.City).Sortable().Searchable(),
						),
						// An organiser who searches a city reads how many seats
						// its venues hold together.
						table.NewTextColumn(&v.Capacity).Numeric(0).Suffix(newsroom.Words.Label("venues.seats_suffix")).Sortable().Summarize(table.NewSum()),
					).From(schema.ContainerSizeXS),
					table.NewPanel(table.NewCustomColumn(&v.Location, "LocationColumn").Props(LocationAt(15))).Collapsed(),
				).
				ResponsiveContentGrid(schema.Responsive[int]{Default: new(1), At: map[schema.ContainerSize]int{schema.ContainerSize3XL: 2, schema.ContainerSize5XL: 3}}).
				ClientSide()
		}).
		RecordActions(action.NewViewAction(), action.NewEditAction(), action.NewDeleteAction()).
		// An organiser reading about a venue plans the next night there, once
		// nothing else is on around it.
		ViewHeaderActions(action.NewRecordAction(ScheduleMeetup{meetups}), meetupsNearby(meetups), action.NewEditAction())
}

// The meetups within 50 km of the venue, other venues' among them, which an
// organizer checks before booking another night there.
func meetupsNearby(meetups *Resource[models.Meetup]) *action.URLAction[models.Venue] {
	degrees := func(at float64) schema.FilterValue {
		return schema.FilterValue{Value: strconv.FormatFloat(at, 'f', -1, 64)}
	}

	return action.NewURLAction[models.Venue]("Meetups nearby").
		Label(newsroom.Words.Label("venues.meetups_nearby")).
		Icon(schema.IconRadar).
		URLFunc(func(ctx context.Context, venue *models.Venue) (string, error) {
			if venue.Location == nil {
				return "", nil
			}
			at := venue.Location.V

			return widgets.NewListURL(meetups).
				FilterNamed("near", schema.FilterValue{Fields: map[string]schema.FilterValue{
					"place": {Fields: map[string]schema.FilterValue{"lat": degrees(at.Lat), "lng": degrees(at.Lng)}},
					"km":    {Value: "50"},
				}}).
				URL(ctx)
		})
}

// The form that books a venue from a meetup's venue select: what the night
// needs, its name, seats and address. Its photos, amenities and door code
// wait for the venue's own page.
func bookingForm(v *models.Venue) *form.Form {
	return form.New(
		form.NewTextInput(&v.Name).Required().MaxLength(255),
		form.NewTextInput(&v.Capacity).Required().MinValue(1).Suffix(newsroom.Words.Label("venues.seats")),
		form.NewTextInput(&v.Address).Required().MaxLength(255).ColumnSpanFull(),
		form.NewTextInput(&v.City).Required().MaxLength(100),
		countrySelect(v),
	).Columns(2)
}

// The countries where the magazine runs its meetups.
func countrySelect(v *models.Venue) *form.Select {
	return form.NewCountrySelect(&v.CountryCode).Label(newsroom.Words.Label("venues.country")).Only("VN", "SG", "TH").Required()
}

// A meetup's venue select fixes a venue with it too.
func venueForm(v *models.Venue) *form.Form {
	icons := map[string]schema.Icon{}
	names := map[string]i18n.Label{}
	for _, amenity := range models.Amenities {
		icons[string(amenity)], names[string(amenity)] = amenity.Icon(), amenity.Label()
	}

	return form.New(
		form.NewTextInput(&v.Name).Required().MaxLength(255),
		form.NewTextInput(&v.Capacity).Required().MinValue(1).Suffix(newsroom.Words.Label("venues.seats")),
		// A heading over the address rather than a second box in the form's card.
		form.NewFieldset(newsroom.Words.Label("venues.address")).WithoutBorder().Columns(2).ColumnSpanFull().Schema(
			form.NewTextInput(&v.Address).Label(newsroom.Words.Label("venues.street")).Required().MaxLength(255).ColumnSpanFull(),
			// Read together on an envelope, so they share one control: the
			// postcode, then the city.
			form.NewFusedGroup(newsroom.Words.Label("venues.postal_code_and_city")).Columns(3).Schema(
				// Vietnamese and Singaporean postcodes are six digits, and
				// Thai ones five. The token lets the browser's contact
				// AutoFill fill the postcode itself.
				form.NewTextInput(&v.PostalCode).
					Integer().
					MinLength(5).
					MaxLength(6).
					Autocomplete(schema.AutocompletePostalCode),
				// The cities that already host meetups come first, written
				// as the website writes them.
				form.NewTextInput(&v.City).
					Required().
					MaxLength(100).
					Datalist("Hà Nội", "Hồ Chí Minh City", "Đà Nẵng", "Singapore", "Bangkok").
					Autocapitalize(schema.AutocapitalizeWords).
					Autocomplete(schema.AutocompleteAddressLevel2).
					ColumnSpan(2),
			),
			countrySelect(v),
			// Fills the map's pin below from the address, which organisers
			// then adjust by hand.
			form.NewActions(action.NewFormAction(LocateOnMap{})),
		),
		// Organisers paste the venue's number into their phones on the night.
		form.NewTextInput(&v.Phone).Tel().MaxLength(30).Copyable(),
		form.NewTextInput(&v.Website).URL().PrefixIcon(schema.IconGlobe).MaxLength(255),
		// The organisers know the amenities by their icons, and each one
		// names itself on hover.
		form.NewToggleButtons(&v.Amenities).
			EnumOptions(models.Amenities...).
			Icons(icons).
			Tooltips(names).
			HiddenButtonLabels().
			Multiple().
			ColumnSpanFull(),
		// The door code and the Wi-Fi are the community team's, who open the
		// venue on the night and read the details in the order that they set,
		// the door code first.
		form.NewKeyValue(&v.Details).
			VisibleFor(policies.ViewVenueDetails).
			KeyLabel(newsroom.Words.Label("venues.detail")).
			ValueLabel(newsroom.Words.Label("venues.value")).
			KeyPlaceholder(newsroom.Words.Label("venues.door_code")).
			ValuePlaceholder("2468#").
			HelperText(newsroom.Words.Label("venues.details_help")).
			ColumnSpanFull(),
		// The first photo leads on the website, whose gallery shows ten at
		// most.
		form.NewFileUpload(&v.Photos).
			Image().
			Disk("public").
			Directory("venues").
			Reorderable().
			MaxFiles(10).
			PanelLayout(schema.PanelLayoutGrid).
			AppendFiles().
			ColumnSpanFull(),
		// Hanoi, where most of the venues are, until the organiser drops a
		// pin.
		form.NewCustomField(&v.Location, "MapPicker").
			Props(MapPickerAt([2]float64{21.0285, 105.8542}, 12)).
			ColumnSpanFull(),
	).Columns(2)
}

// The meetups held at a venue. Its View page shows them read-only, and its
// edit page books another meetup there and calls one off when the venue falls
// through.
func venueMeetups() *halogen.RelationManager[models.Venue, models.Meetup, models.User] {
	return panels.NewRelationManager(func(v *models.Venue) *[]models.Meetup { return &v.Meetups }).
		Title(newsroom.Words.Label("venues.meetups")).
		Icon(schema.IconCalendarDays).
		RecordTitleAttribute(func(m *models.Meetup) *string { return &m.Title }).
		Form(func(m *models.Meetup) *form.Form {
			return form.New(
				form.NewTextInput(&m.Title).Required().MaxLength(255),
				form.NewSelect(&m.Kind).EnumOptions(models.MeetupKinds...).Required(),
				form.NewDateTimePicker(&m.StartsAt).Required().Timezone(meetupZone),
			)
		}).
		Table(func(m *models.Meetup) *table.Table {
			return table.New(
				table.NewIconColumn(&m.Kind).
					Icons(
						table.ValueIcon(models.MeetupKindTalk, schema.IconPresentation),
						table.ValueIcon(models.MeetupKindWorkshop, schema.IconHammer),
						table.ValueIcon(models.MeetupKindSocial, schema.IconCoffee),
					).
					Colors(
						table.ValueColor(models.MeetupKindTalk, schema.ColorInfo),
						table.ValueColor(models.MeetupKindWorkshop, schema.ColorWarning),
						table.ValueColor(models.MeetupKindSocial, schema.ColorSuccess),
					),
				table.NewTextColumn(&m.Title).Searchable(),
				table.NewTextColumn(&m.StartsAt).DateTime().Sortable(),
				table.NewProgressColumn(&m.ReservedSeats).Label(newsroom.Words.Label("venues.reserved")).Max(&m.Capacity).Thresholds(reservedSeats...),
			).DefaultSort(&m.StartsAt, table.SortDirectionDesc)
		}).
		RecordActions(action.NewEditAction(), action.NewRecordAction(CancelMeetup{}), action.NewDeleteAction())
}
