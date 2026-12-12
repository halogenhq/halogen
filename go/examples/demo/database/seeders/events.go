package seeders

import (
	"context"
	"fmt"
	"strings"
	"time"

	"go.laravel.com/date"
	"go.laravel.com/db"
	"go.laravel.com/model"

	"demo/models"
)

// place is a venue of the seed.
type place struct {
	name        string
	address     string
	city        string
	countryCode string
	postalCode  string
	phone       string
	capacity    int32
	amenities   []models.Amenity
	details     map[string]string
	// photos are the paths of its photos on the public disk.
	photos   []string
	location models.Location
}

var venues = []place{
	{
		name: "The Forge Loft", address: "12 Hang Bai, Hoan Kiem", city: "Hanoi", countryCode: "VN",
		postalCode: "100000", phone: "+84 24 3826 0100", capacity: 80,
		amenities: []models.Amenity{models.AmenityWifi, models.AmenityProjector, models.AmenityStepFreeAccess},
		details:   map[string]string{"Wi-Fi": "Forge-Guest", "Door code": "2468#", "Contact": "Chi Vo"},
		photos:    []string{"venues/hanoi-1.jpg", "venues/hanoi-2.jpg"},
		location:  models.Location{Lat: 21.0245, Lng: 105.8532},
	},
	{
		name: "Saigon Assembly Hall", address: "45 Le Loi, District 1", city: "Ho Chi Minh City", countryCode: "VN",
		postalCode: "700000", phone: "+84 28 3822 0200", capacity: 150,
		amenities: []models.Amenity{
			models.AmenityWifi, models.AmenityProjector, models.AmenityParking, models.AmenityStepFreeAccess,
		},
		details:  map[string]string{"Wi-Fi": "Assembly-Events", "Contact": "Front desk, ground floor"},
		photos:   []string{"venues/saigon-1.jpg", "venues/saigon-2.jpg"},
		location: models.Location{Lat: 10.7731, Lng: 106.7009},
	},
	{
		name: "Han River Studio", address: "88 Bach Dang, Hai Chau", city: "Da Nang", countryCode: "VN",
		postalCode: "550000", phone: "+84 236 382 0300", capacity: 40,
		amenities: []models.Amenity{models.AmenityWifi, models.AmenityParking},
		details:   map[string]string{"Wi-Fi": "HanRiver", "Door code": "1357"},
		photos:    []string{"venues/da-nang-1.jpg", "venues/da-nang-2.jpg"},
		location:  models.Location{Lat: 16.0678, Lng: 108.2244},
	},
	{
		name: "Marina Commons", address: "1 Straits View", city: "Singapore", countryCode: "SG",
		postalCode: "018989", phone: "+65 6800 0400", capacity: 120,
		amenities: []models.Amenity{models.AmenityWifi, models.AmenityProjector, models.AmenityStepFreeAccess},
		details:   map[string]string{"Wi-Fi": "Commons-Guest", "Contact": "Level 3 reception"},
		photos:    []string{"venues/singapore-1.jpg", "venues/singapore-2.jpg"},
		location:  models.Location{Lat: 1.2789, Lng: 103.8536},
	},
}

// speaker is a guest speaker of the seed: their name, talk and minutes, and
// the email of a keynote speaker and their GitHub user name.
type speaker struct {
	name    string
	topic   string
	minutes int32
	email   string
	github  string
}

// slot is a slot of a meetup's programme: its title, its start in Hanoi time
// and its minutes.
type slot struct {
	title   string
	hour    int
	minute  int
	minutes int32
}

// event is a meetup of the seed.
type event struct {
	title string
	kind  models.MeetupKind
	level models.Level
	// venue is the venue's index in venues, or -1 for an online meetup.
	venue int
	// days are from the run's date: five meetups are past, three upcoming.
	days          int
	capacity      *int32
	reservedSeats int32
	price         *int64
	topics        []string
	keywords      string
	languages     []string
	audiences     []models.Audience
	blurb         string
	speakers      []speaker
	agenda        []slot
}

// slides is the path of the first meetup's deck on the public disk, and the
// name it had on its speaker's computer.
const (
	slides     = "slides/shipping-rust.pdf"
	slidesName = "Shipping Rust - Rust in production.pdf"
)

var meetups = []event{
	{
		title: "Rust in production: the first year", kind: models.MeetupKindTalk, level: models.LevelIntermediate,
		venue: 0, days: -120, capacity: new(int32(80)), reservedSeats: 6,
		topics: []string{"Rust", "Operations"}, keywords: "rust,production,hanoi",
		languages: []string{"vi", "en"}, audiences: []models.Audience{models.AudienceExperts, models.AudienceTeams},
		blurb: "Two teams look back on a year of running Rust services.",
		speakers: []speaker{
			{"Lan Phan", "Shipping Rust to production", 30, "lan.phan@example.net", "lanphan"},
			{"Marco Rossi", "Observability without a GC", 25, "", "mrossi"},
		},
		agenda: []slot{
			{"Doors open", 18, 0, 30},
			{"Shipping Rust to production", 18, 30, 30},
			{"Observability without a GC", 19, 0, 25},
			{"Questions and drinks", 19, 30, 45},
		},
	},
	{
		title: "Hands-on PostgreSQL tuning", kind: models.MeetupKindWorkshop, level: models.LevelAdvanced,
		venue: 1, days: -90, capacity: new(int32(30)), reservedSeats: 4, price: new(int64(150_000)),
		topics: []string{"PostgreSQL", "Performance"}, keywords: "postgresql,tuning,workshop",
		languages: []string{"en"}, audiences: []models.Audience{models.AudienceExperts},
		blurb:    "Bring a laptop and a slow query; leave with a fast one.",
		speakers: []speaker{{"Aisha Rahman", "Reading query plans", 90, "aisha.rahman@example.net", ""}},
		agenda: []slot{
			{"Setup", 9, 0, 30},
			{"Reading query plans", 9, 30, 90},
			{"Indexes that pay", 11, 0, 60},
		},
	},
	{
		title: "The Forge summer social", kind: models.MeetupKindSocial, level: models.LevelOpen,
		venue: 2, days: -60,
		topics: []string{"Community"}, languages: []string{"vi"},
		audiences: []models.Audience{models.AudienceBeginners, models.AudienceStudents, models.AudienceTeams},
		blurb:     "Readers, writers and editors by the river.",
		agenda: []slot{
			{"Welcome", 17, 30, 15},
			{"Lightning talks", 17, 45, 45},
			{"Dinner", 18, 30, 90},
		},
	},
	{
		title: "Accessible React forms", kind: models.MeetupKindWorkshop, level: models.LevelBeginner,
		venue: 3, days: -30, capacity: new(int32(40)), reservedSeats: 2,
		topics: []string{"React", "Accessibility"}, keywords: "react,accessibility,forms",
		languages: []string{"en"}, audiences: []models.Audience{models.AudienceBeginners, models.AudienceStudents},
		blurb:    "Labels, errors and focus: forms everyone can fill in.",
		speakers: []speaker{{"Grace Lim", "Forms that talk", 45, "grace.lim@example.net", "gracelim"}},
		agenda: []slot{
			{"Forms that talk", 18, 30, 45},
			{"Fixing a real form", 19, 15, 60},
			{"Wrap-up", 20, 15, 15},
		},
	},
	{
		title: "Type-safe admin panels", kind: models.MeetupKindTalk, level: models.LevelIntermediate,
		venue: -1, days: -10,
		topics: []string{"Rust", "Laravel"}, keywords: "admin,rust,laravel",
		languages: []string{"en", "vi"}, audiences: []models.Audience{models.AudienceTeams},
		blurb:    "Declaring an admin panel in Rust, streamed from the newsroom.",
		speakers: []speaker{{"Linh Tran", "From schema to screen", 40, "test@example.com", ""}},
		agenda: []slot{
			{"From schema to screen", 19, 0, 40},
			{"Live questions", 19, 40, 20},
			{"Roadmap", 20, 0, 15},
		},
	},
	{
		title: "WebAssembly beyond the browser", kind: models.MeetupKindTalk, level: models.LevelIntermediate,
		venue: 0, days: 6, capacity: new(int32(80)), reservedSeats: 8,
		topics: []string{"WebAssembly", "Rust"}, keywords: "webassembly,wasi,rust",
		languages: []string{"vi", "en"}, audiences: []models.Audience{models.AudienceExperts, models.AudienceTeams},
		blurb: "Components, WASI and the server side of WebAssembly.",
		speakers: []speaker{
			{"Bao Le", "Components in practice", 30, "contributor@example.com", "baole"},
			{"Hana Sato", "WASI for the rest of us", 30, "", "hanasato"},
		},
		agenda: []slot{
			{"Doors open", 18, 0, 30},
			{"Components in practice", 18, 30, 30},
			{"WASI for the rest of us", 19, 0, 30},
			{"Panel", 19, 30, 30},
			{"Drinks", 20, 0, 60},
		},
	},
	{
		title: "Year-end editors' social", kind: models.MeetupKindSocial, level: models.LevelOpen,
		venue: 1, days: 21, capacity: new(int32(120)), reservedSeats: 10,
		topics: []string{"Community"}, languages: []string{"vi", "en"},
		audiences: []models.Audience{models.AudienceBeginners, models.AudienceTeams},
		blurb:     "The year's best stories, read by the people who wrote them.",
		agenda: []slot{
			{"Welcome", 18, 0, 15},
			{"Readings", 18, 15, 60},
			{"Party", 19, 15, 120},
		},
	},
	{
		title: "Masterclass: async Rust internals", kind: models.MeetupKindWorkshop, level: models.LevelMasterclass,
		venue: 0, days: 35, capacity: new(int32(20)), reservedSeats: 2,
		topics: []string{"Rust", "Async"}, keywords: "rust,async,tokio",
		languages: []string{"en"}, audiences: []models.Audience{models.AudienceExperts},
		blurb:    "Futures, wakers and executors, from the inside.",
		speakers: []speaker{{"Arjun Mehta", "Inside an executor", 120, "arjun.mehta@example.net", "arjunm"}},
		agenda: []slot{
			{"Futures and wakers", 9, 0, 90},
			{"Building an executor", 10, 45, 120},
			{"Review", 13, 30, 30},
		},
	},
}

// hanoiOffset is how many hours Hanoi is ahead of UTC, all year.
const hanoiOffset = 7

// events seeds the events desk: four venues, and eight meetups, five past and
// three upcoming, one online and one paid, with their programmes and
// speakers; then the newsroom's latest post invites its readers to the next
// meetup with its card.
func events(ctx context.Context) error {
	if err := store(ctx, "public", slides); err != nil {
		return err
	}
	venueIDs := make([]int64, len(venues))
	for i, p := range venues {
		if err := store(ctx, "public", p.photos...); err != nil {
			return err
		}
		venue := models.Venue{
			Name:        p.name,
			Address:     p.address,
			City:        p.city,
			CountryCode: p.countryCode,
			PostalCode:  &p.postalCode,
			Phone:       &p.phone,
			Website:     new("https://theforge.example/venues/" + strings.ReplaceAll(strings.ToLower(p.city), " ", "-")),
			Capacity:    p.capacity,
			Amenities:   db.NewJSON(p.amenities),
			Details:     db.NewJSON(p.details),
			Photos:      db.NewJSON(p.photos),
			Location:    new(db.NewJSON(p.location)),
		}
		if err := model.Create(ctx, &venue); err != nil {
			return err
		}
		venueIDs[i] = venue.ID
	}

	for index, e := range meetups {
		if err := createMeetup(ctx, index, e, venueIDs); err != nil {
			return err
		}
	}

	next, err := model.Query[models.Meetup]().Where("starts_at", ">=", date.Now(ctx)).OrderBy("starts_at").First(ctx)
	if err != nil {
		return err
	}
	latest, err := model.Query[models.Post]().Latest("created_at").First(ctx)
	if err != nil {
		return err
	}
	content := ""
	if latest.Content != nil {
		content = *latest.Content
	}
	card := fmt.Sprintf(`<div data-type="customBlock" data-id="meetup-card" data-config="{&quot;meetup_id&quot;:%d}"></div>`, next.ID)

	return model.Update(ctx, &latest, db.Values{"content": content + card})
}

// createMeetup creates the index-th meetup and its programme, whose slots
// are confirmed once it's past, and the first two of an upcoming one.
func createMeetup(ctx context.Context, index int, e event, venueIDs []int64) error {
	hour, minute := 18, 30
	if len(e.agenda) > 0 {
		hour, minute = e.agenda[0].hour, e.agenda[0].minute
	}
	startsAt := at(ctx, e.days, hour-hanoiOffset, minute)
	online := e.venue < 0
	speakers := make([]models.Speaker, len(e.speakers))
	for i, s := range e.speakers {
		speakers[i] = models.Speaker{Name: s.name, Topic: s.topic, Minutes: s.minutes, Email: optional(s.email),
			Keynote: s.email != "", GitHub: optional(s.github)}
	}
	deck, deckNames := []string{}, map[string]string{}
	if index == 0 {
		deck, deckNames = []string{slides}, map[string]string{slides: slidesName}
	}
	meetup := models.Meetup{
		Title:                e.title,
		Kind:                 e.kind,
		Level:                e.level,
		StartsAt:             startsAt,
		EndsAt:               new(startsAt.Add(3 * time.Hour)),
		RegistrationClosesAt: new(startsAt.Add(-24 * time.Hour)),
		Online:               online,
		Capacity:             e.capacity,
		ReservedSeats:        e.reservedSeats,
		Paid:                 e.price != nil,
		Price:                e.price,
		Topics:               db.NewJSON(e.topics),
		Keywords:             optional(e.keywords),
		Languages:            db.NewJSON(e.languages),
		Audiences:            db.NewJSON(e.audiences),
		Description:          new(db.NewJSON(description(e.blurb))),
		Slides:               db.NewJSON(deck),
		SlideNames:           db.NewJSON(deckNames),
		Speakers:             db.NewJSON(speakers),
		CreatedAt:            at(ctx, min(e.days, 0)-45, 2, 0),
	}
	if online {
		meetup.StreamURL = new("https://stream.theforge.example/live/admin-panels")
		meetup.StreamKey = new("live_forge_2f9c41")
	} else {
		meetup.VenueID = &venueIDs[e.venue]
	}
	if err := model.Create(ctx, &meetup); err != nil {
		return err
	}

	for i, s := range e.agenda {
		position := int32(i + 1)
		item := models.AgendaItem{
			MeetupID:  meetup.ID,
			Title:     s.title,
			StartsAt:  fmt.Sprintf("%02d:%02d:00", s.hour, s.minute),
			Minutes:   new(s.minutes),
			Position:  position,
			Confirmed: e.days < 0 || position <= 2,
		}
		if err := model.Create(ctx, &item); err != nil {
			return err
		}
	}

	return nil
}

// description returns a paragraph as TipTap JSON, as the meetup form's rich
// editor writes it.
func description(text string) map[string]any {
	return map[string]any{
		"type": "doc",
		"content": []any{map[string]any{
			"type":    "paragraph",
			"content": []any{map[string]any{"type": "text", "text": text}},
		}},
	}
}
