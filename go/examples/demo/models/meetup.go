package models

import (
	"time"

	"go.laravel.com/db"
	"go.laravel.com/model"

	"halogenhq.dev/halogen/schema"

	medialibrary "github.com/halogenhq/halogen-media-library/go"
	signature "github.com/halogenhq/halogen-signature/go"
)

// MeetupKind is what happens at a meetup.
type MeetupKind string

// The kinds of meetup.
const (
	MeetupKindTalk     MeetupKind = "talk"
	MeetupKindWorkshop MeetupKind = "workshop"
	MeetupKindSocial   MeetupKind = "social"
)

// MeetupKinds are the kinds in the order the meetup form offers them.
var MeetupKinds = []MeetupKind{MeetupKindTalk, MeetupKindWorkshop, MeetupKindSocial}

// Label names the kind in the staff member's language.
func (k MeetupKind) Label() string {
	switch k {
	case MeetupKindTalk:
		return "Talk"
	case MeetupKindWorkshop:
		return "Workshop"
	case MeetupKindSocial:
		return "Social"
	}

	return string(k)
}

// Color is the color of the kind's button in the meetup form.
func (k MeetupKind) Color() schema.Color {
	switch k {
	case MeetupKindTalk:
		return schema.ColorPrimary
	case MeetupKindWorkshop:
		return schema.ColorWarning
	case MeetupKindSocial:
		return schema.ColorSuccess
	}

	return ""
}

// Icon is the icon of the kind's button in the meetup form.
func (k MeetupKind) Icon() schema.Icon {
	switch k {
	case MeetupKindTalk:
		return schema.IconPresentation
	case MeetupKindWorkshop:
		return schema.IconHammer
	case MeetupKindSocial:
		return schema.IconCoffee
	}

	return ""
}

// Level is how much a meetup expects its audience to know.
type Level string

// The levels of a meetup.
const (
	// LevelOpen is for anyone.
	LevelOpen         Level = "open"
	LevelBeginner     Level = "beginner"
	LevelIntermediate Level = "intermediate"
	LevelAdvanced     Level = "advanced"
	// LevelMasterclass is by invitation only.
	LevelMasterclass Level = "masterclass"
)

// Levels are the levels from the most open to the most demanding.
var Levels = []Level{LevelOpen, LevelBeginner, LevelIntermediate, LevelAdvanced, LevelMasterclass}

// Label names the level in the staff member's language.
func (l Level) Label() string {
	switch l {
	case LevelOpen:
		return "Open to all"
	case LevelBeginner:
		return "Beginner"
	case LevelIntermediate:
		return "Intermediate"
	case LevelAdvanced:
		return "Advanced"
	case LevelMasterclass:
		return "Masterclass"
	}

	return string(l)
}

// Audience is whom a meetup is for.
type Audience string

// The audiences of a meetup.
const (
	// AudienceBeginners are new to the meetup's stack.
	AudienceBeginners Audience = "beginners"
	// AudienceExperts ship it in production.
	AudienceExperts Audience = "experts"
	// AudienceStudents are at university or a bootcamp.
	AudienceStudents Audience = "students"
	// AudienceTeams are companies that send a group.
	AudienceTeams Audience = "teams"
)

// Audiences are the audiences in the order the meetup form offers them.
var Audiences = []Audience{AudienceBeginners, AudienceExperts, AudienceStudents, AudienceTeams}

// Label names the audience in the staff member's language.
func (a Audience) Label() string {
	switch a {
	case AudienceBeginners:
		return "Beginners"
	case AudienceExperts:
		return "Experts"
	case AudienceStudents:
		return "Students"
	case AudienceTeams:
		return "Teams"
	}

	return string(a)
}

// Description says whom the audience means, under its checkbox, in the
// staff member's language.
func (a Audience) Description() string {
	switch a {
	case AudienceBeginners:
		return "New to the topic"
	case AudienceExperts:
		return "Shipping it in production"
	}

	return ""
}

// Speaker is a guest speaker at a meetup, who has no account.
type Speaker struct {
	Name string `json:"name"`
	// Topic is what the speaker talks about.
	Topic string `json:"topic"`
	// Minutes is how long the talk takes.
	Minutes int32 `json:"minutes"`
	// Email is how to reach the speaker, which a keynote speaker leaves.
	Email   *string `json:"email"`
	Keynote bool    `json:"keynote"`
	// GitHub is the speaker's GitHub user name.
	GitHub *string `json:"github"`
	// Headshot is the path of the speaker's photo on the public disk, which
	// the event page shows.
	Headshot *string `json:"headshot"`
}

// Meetup is a community meetup: a talk, a workshop or a social evening, at a
// venue or online.
type Meetup struct {
	model.Model

	ID int64 `json:"id"`
	// VenueID is where the meetup takes place: none for an online meetup.
	VenueID  *int64     `json:"venue_id"`
	Title    string     `json:"title"`
	Kind     MeetupKind `json:"kind" db:",default"`
	Level    Level      `json:"level" db:",default"`
	StartsAt time.Time  `json:"starts_at"`
	EndsAt   *time.Time `json:"ends_at"`
	// RegistrationClosesAt is when registration closes, by the start.
	RegistrationClosesAt *time.Time `json:"registration_closes_at"`
	Online               bool       `json:"online" db:",default"`
	// StreamURL is where an online meetup streams, an HTTPS link.
	StreamURL *string `json:"stream_url" db:"stream_url"`
	// StreamKey is the RTMP key of the stream, which is written but never
	// sent back to the browser.
	StreamKey *string `json:"-"`
	// Capacity is how many people may register: unlimited when empty.
	Capacity *int32 `json:"capacity"`
	// ReservedSeats are the seats kept for sponsors, out of the capacity.
	ReservedSeats int32 `json:"reserved_seats" db:",default"`
	Paid          bool  `json:"paid" db:",default"`
	// Price is the entry price of a paid meetup, in VND.
	Price *int64 `json:"price"`
	// Hashtags are the hashtags that the meetup's announcements carry, one
	// word each.
	Hashtags db.JSON[[]string] `json:"hashtags"`
	// Topics are the editors' topics, Spatie's tags of the type topic, which
	// the Tags plugin writes.
	Topics []string `json:"topics" db:"-"`
	// Keywords are the event page's meta keywords, joined by commas.
	Keywords *string `json:"keywords"`
	// Languages are the languages the meetup is held in, such as vi and en.
	Languages db.JSON[[]string]   `json:"languages"`
	Audiences db.JSON[[]Audience] `json:"audiences"`
	// Description is the short public blurb, as TipTap JSON.
	Description *db.JSON[map[string]any] `json:"description"`
	// Photos are the night's photos, Spatie's media of the collection photos,
	// which the Media library plugin writes.
	Photos []medialibrary.MediaItem `json:"photos" db:"-"`
	// RoomReturn is the signature of the venue's caretaker for the room, which
	// the Signature plugin writes.
	RoomReturn *signature.Value `json:"room_return" db:"-"`
	// Slides are the paths of the speakers' decks on the public disk, as
	// PDFs, after the meetup.
	Slides db.JSON[[]string] `json:"slides"`
	// SlideNames are the names that the decks had on the speakers'
	// computers, by path, which the downloads keep.
	SlideNames db.JSON[map[string]string] `json:"slide_names" db:",default"`
	// Speakers are the guest speakers, in the order they take the stage.
	Speakers db.JSON[[]Speaker] `json:"speakers"`
	// CancelledAt is when the organisers called the meetup off: none while
	// it goes ahead.
	CancelledAt *time.Time `json:"cancelled_at"`
	// CancellationReason is why the meetup was called off, which its event
	// page tells the registrants.
	CancellationReason *string   `json:"cancellation_reason"`
	CreatedAt          time.Time `json:"created_at"`
	UpdatedAt          time.Time `json:"updated_at"`

	Venue *Venue `json:"venue,omitzero" model:"belongs_to"`
	// AgendaItems are the programme, in order, which the meetup form writes.
	AgendaItems []AgendaItem `json:"agenda_items,omitzero" model:"has_many"`
	// AgendaItemsExists is whether the meetup has a programme.
	AgendaItemsExists *bool `json:"agenda_items_exists,omitzero" model:"exists=agenda_items"`
	// Issues are the newsletter's issues that lead with the meetup.
	Issues []Issue `json:"issues,omitzero" model:"morph_many,name=lead"`
}

// HasUsedItsRoom reports whether the evening took place in a venue's room,
// which the organisers hand back.
func (m *Meetup) HasUsedItsRoom() bool {
	return m.VenueID != nil && m.CancelledAt == nil && !m.StartsAt.After(time.Now())
}

// AgendaItem is a slot of a meetup's programme, which the meetup form writes
// in order.
type AgendaItem struct {
	model.Model

	ID       int64  `json:"id"`
	MeetupID int64  `json:"meetup_id"`
	Title    string `json:"title"`
	// StartsAt is when the slot starts, on the meetup's day, as 18:30:00.
	StartsAt string `json:"starts_at"`
	// Minutes is how long the slot takes.
	Minutes *int32 `json:"minutes"`
	// Position is the slot's place in the programme, from 1.
	Position int32 `json:"position" db:",default"`
	// Confirmed is agreed with its speaker, so it can be rescheduled but not
	// removed.
	Confirmed bool      `json:"confirmed" db:",default"`
	CreatedAt time.Time `json:"created_at"`
	UpdatedAt time.Time `json:"updated_at"`

	Meetup *Meetup `json:"meetup,omitzero" model:"belongs_to"`
}
