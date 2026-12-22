package models

import (
	"time"

	translatable "github.com/spatie/laravel-translatable-go"
	"go.laravel.com/db"
	"go.laravel.com/model"
)

// Edition is one of the newsletter's editions, which a reader subscribes to.
type Edition struct {
	Key   string
	Label string
}

// Editions are the newsletter's editions.
var Editions = []Edition{
	{"weekly", "The Weekly Forge"},
	{"releases", "Release notes"},
	{"events", "Meetups and events"},
	{"careers", "Careers"},
}

// SubscriberStatus is where a reader is in the double opt-in, and after it.
type SubscriberStatus string

// The places of a reader in the double opt-in.
const (
	// SubscriberStatusPending hasn't opened the confirmation email yet.
	SubscriberStatusPending      SubscriberStatus = "pending"
	SubscriberStatusSubscribed   SubscriberStatus = "subscribed"
	SubscriberStatusUnsubscribed SubscriberStatus = "unsubscribed"
	// SubscriberStatusBounced is an address that no longer takes mail.
	SubscriberStatusBounced SubscriberStatus = "bounced"
)

// SubscriberSource is where a reader subscribed from, which
// Subscriber.Source holds.
type SubscriberSource string

// The places that readers subscribe from: the website's form, the panel, and
// the imported sign-up sheets.
const (
	SubscriberSourceWebsite SubscriberSource = "website"
	SubscriberSourcePanel   SubscriberSource = "panel"
	SubscriberSourceImport  SubscriberSource = "import"
)

// SubscriberSources are the sources in the order the segment's rules offer
// them.
var SubscriberSources = []SubscriberSource{SubscriberSourceWebsite, SubscriberSourcePanel, SubscriberSourceImport}

// Label names the source in the staff member's language.
func (s SubscriberSource) Label() string {
	switch s {
	case SubscriberSourceWebsite:
		return "Website"
	case SubscriberSourcePanel:
		return "Panel"
	case SubscriberSourceImport:
		return "Import"
	}

	return string(s)
}

// SubscriberTag is what an issue's editor's note fills in for each reader it
// greets.
type SubscriberTag string

// The merge tags of an editor's note.
const (
	SubscriberTagFirstName SubscriberTag = "first_name"
	SubscriberTagEmail     SubscriberTag = "email"
)

// Subscriber is a reader of the newsletter.
type Subscriber struct {
	model.Model

	ID int64 `json:"id"`
	// PublicationID is the title whose newsletter the reader subscribes to.
	PublicationID int64            `json:"publication_id"`
	Email         string           `json:"email"`
	FirstName     string           `json:"first_name"`
	LastName      *string          `json:"last_name"`
	Status        SubscriberStatus `json:"status" db:",default"`
	// Interests are the editions they read, keys of Editions.
	Interests db.JSON[[]string] `json:"interests"`
	// Locale is the language of their newsletter, en or vi.
	Locale string `json:"locale" db:",default"`
	// Source is where they subscribed, a SubscriberSource.
	Source string `json:"source" db:",default"`
	// ConfirmedAt is when they confirmed their address.
	ConfirmedAt *time.Time `json:"confirmed_at"`
	CreatedAt   time.Time  `json:"created_at"`
	UpdatedAt   time.Time  `json:"updated_at"`

	Publication *Publication `json:"publication,omitzero" model:"belongs_to"`
}

// MergeTag returns what tag reads for this reader.
func (s *Subscriber) MergeTag(tag SubscriberTag) string {
	if tag == SubscriberTagEmail {
		return s.Email
	}

	return s.FirstName
}

// IssueStatus is where an issue is on its way to the readers.
type IssueStatus string

// The places of an issue on its way to the readers.
const (
	IssueStatusDraft IssueStatus = "draft"
	// IssueStatusScheduled goes out at its SendAt.
	IssueStatusScheduled IssueStatus = "scheduled"
	IssueStatusSent      IssueStatus = "sent"
)

// HeadingBlock is a heading that opens a part of an issue.
type HeadingBlock struct {
	Content string `json:"content"`
}

// StoryBlock is a story the issue links to, usually one of the magazine's
// posts.
type StoryBlock struct {
	// PostID is the magazine's post that the story is, if it is one.
	PostID  *int64 `json:"post_id"`
	Post    *Post  `json:"post,omitzero" model:"belongs_to"`
	Title   string `json:"title"`
	Summary string `json:"summary"`
	URL     string `json:"url"`
}

// SponsorBlock is a sponsor's message, which pays for the issue.
type SponsorBlock struct {
	Name  string `json:"name"`
	URL   string `json:"url"`
	Blurb string `json:"blurb"`
	// Logo is the path of the sponsor's logo on the public disk.
	Logo *string `json:"logo"`
}

// IssueSection is one of the blocks an issue is composed from, in order: a
// heading, a story or a sponsor, which its type names and its data holds.
type IssueSection struct {
	Type string `json:"type"`
	Data any    `json:"data"`
}

// The types of an issue's blocks.
const (
	IssueSectionHeading = "heading"
	IssueSectionStory   = "story"
	IssueSectionSponsor = "sponsor"
)

// Issue is an issue of the newsletter, composed in the panel and sent to the
// subscribers.
type Issue struct {
	model.Model

	ID int64 `json:"id"`
	// PublicationID is the title that the issue belongs to.
	PublicationID int64 `json:"publication_id"`
	// Number is the issue's number, which it keeps once created.
	Number  int32  `json:"number"`
	Subject string `json:"subject"`
	// Preheader is the line that email clients show after the subject, in
	// each language that readers take the newsletter in, as
	// {"en": "..", "vi": ".."}.
	Preheader *db.JSON[any] `json:"preheader"`
	LeadType  *string       `json:"lead_type"`
	LeadID    *int64        `json:"lead_id"`
	// Intro is the editor's note that opens the issue, in HTML, which greets
	// each reader through its merge tags.
	Intro    *string                 `json:"intro"`
	Sections db.JSON[[]IssueSection] `json:"sections"`
	// TrackOpens is whether the email reports when it's opened, which the
	// database turns on for an issue that leaves it out.
	TrackOpens *bool       `json:"track_opens" db:",default"`
	Status     IssueStatus `json:"status" db:",default"`
	// SendAt is when a scheduled issue goes out.
	SendAt *time.Time `json:"send_at"`
	SentAt *time.Time `json:"sent_at"`
	// Readers is the readers whom a sent issue goes to, and Reached those
	// whose email has left so far.
	Readers   *int32    `json:"readers"`
	Reached   *int32    `json:"reached"`
	CreatedAt time.Time `json:"created_at"`
	UpdatedAt time.Time `json:"updated_at"`

	Publication *Publication `json:"publication,omitzero" model:"belongs_to"`
	// Lead is what the issue leads with, nil once it's deleted.
	Lead Leadable `json:"lead,omitzero" model:"morph_to"`
}

// Delivery is how an issue of the newsletter reached its readers, as the
// newsletter's provider reports it: once it's sent, and again as its readers
// open it. Nobody types it in the panel.
type Delivery struct {
	model.Model

	ID      int64 `json:"id"`
	IssueID int64 `json:"issue_id"`
	// Delivered is the addresses that took the email.
	Delivered int32 `json:"delivered"`
	// Opened is the readers who opened it, which an issue that tracks no
	// opens leaves at zero.
	Opened int32 `json:"opened"`
	// Bounced is the addresses that refused it.
	Bounced   int32     `json:"bounced"`
	CreatedAt time.Time `json:"created_at"`
	UpdatedAt time.Time `json:"updated_at"`

	Issue *Issue `json:"issue,omitzero" model:"belongs_to"`
}

// TranslatableAttributes returns the columns that Spatie's
// laravel-translatable-go translates: the preheader.
func (*Issue) TranslatableAttributes() []string { return []string{"preheader"} }

// TranslationAttribute returns column's map of locales.
func (i *Issue) TranslationAttribute(column string) (any, error) {
	if column != "preheader" {
		return nil, translatable.ErrNotTranslatable
	}
	if i.Preheader == nil {
		return nil, nil
	}

	return i.Preheader.V, nil
}

// SetTranslationAttribute sets column's map of locales to value.
func (i *Issue) SetTranslationAttribute(column string, value any) error {
	if column != "preheader" {
		return translatable.ErrNotTranslatable
	}
	i.Preheader = new(db.NewJSON(value))

	return nil
}

// Leadable is what an issue leads with: a *Post, or a *Meetup that comes up.
type Leadable interface{ leadable() }

func (*Post) leadable()   {}
func (*Meetup) leadable() {}
