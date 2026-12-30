package seeders

import (
	"context"
	"fmt"
	"strconv"
	"strings"
	"time"

	"go.laravel.com/db"
	"go.laravel.com/model"

	settings "github.com/halogenhq/halogen-settings/go"

	"demo/admin"
	"demo/models"
)

var firstNames = []string{
	"Anh", "Binh", "Chau", "Dao", "Giang", "Hieu", "Huong", "Khanh", "Linh", "Long", "Mai", "Nam", "Nhung", "Phuc",
	"Quynh", "Tam", "Thao", "Trang", "Viet", "Yen",
}

var lastNames = []string{
	"Nguyen", "Tran", "Le", "Pham", "Hoang", "Huynh", "Phan", "Vu", "Vo", "Dang", "Bui", "Do", "Ho", "Ngo", "Duong",
	"Ly", "Tan", "Lim", "Wong", "Singh", "Kumar", "Silva", "Garcia", "Muller", "Smith",
}

type issue struct {
	subject string
	// The preheader in English and in Vietnamese: a draft's waits for its
	// Vietnamese.
	preheader, vietnamese string
	intro                 string
	// The title of the post, or of the meetup, that the issue leads with.
	post, meetup string
}

// The preheader in each language that the newsletter's readers take it in.
func (is issue) preheaders() *db.JSON[any] {
	lines := map[string]any{"en": is.preheader}
	if is.vietnamese != "" {
		lines["vi"] = is.vietnamese
	}

	return new(db.NewJSON[any](lines))
}

// What the newsletter's provider reported of The Forge's first three issues:
// the addresses that took each, the readers who opened it and the addresses
// that refused it. The third tracks no opens, and the fourth waits for its
// report.
var deliveries = []models.Delivery{
	{Delivered: 482, Opened: 213, Bounced: 6},
	{Delivered: 488, Opened: 197, Bounced: 4},
	{Delivered: 491, Opened: 0, Bounced: 3},
}

// The readers whom each of The Forge's sent issues went to, whose addresses
// took the email or refused it, and The Anvil's when its first issue went
// out.
var issueReaders = []int32{488, 492, 494, 495}

const anvilReaders int32 = 45

var issues = []issue{
	{"Rust 1.92 lands", "Plus: a year of Rust in production", "Thêm: một năm chạy Rust trong sản xuất", "The release we've been waiting for is here.", "Rust 1.92: what changed", ""},
	{"Faster queries, fewer indexes", "Our PostgreSQL workshop, written up", "Ghi chép buổi workshop PostgreSQL của chúng tôi", "Bring a slow query to our next workshop.", "", "Hands-on PostgreSQL tuning"},
	{"Forms everyone can fill in", "Accessible React, step by step", "React dễ tiếp cận, từng bước một", "Accessibility is a feature. Here's how to ship it.", "A field guide to accessible forms", ""},
	{"Admin panels, type-safe", "Watch the stream again", "Xem lại buổi phát trực tiếp", "Thanks to everyone who joined us online.", "", "Type-safe admin panels"},
	{"WebAssembly beyond the browser", "Next week in Hanoi", "Tuần sau tại Hà Nội", "Our next meetup is about the server side of WebAssembly.", "", "WebAssembly beyond the browser"},
	{"The year in review", "Our best stories of the year", "", "A draft of the year's last issue.", "", ""},
}

// Numbered from 1, as The Forge's are.
var anvilIssues = []issue{
	{
		"Rust on the ESP32", "Plus: six RISC-V boards on our bench", "Thêm: sáu bo mạch RISC-V trên bàn thử của chúng tôi",
		"Our first issue, for everyone who builds the hardware and the code on it.",
		"Rust on the ESP32-C6, a field guide", "",
	},
	{"Firmware that updates itself", "Over the air, and back again", "", "A draft of our second issue.", "", ""},
}

// The Forge's first readers joined at the edges of 2024 in Hanoi, which a filter in the panel's zone and one in UTC
// count apart: 14 as the year began, 14 in its last minute and 7 as 2025 began.
var launchYear = func() []time.Time {
	hanoi := time.FixedZone("Asia/Ho_Chi_Minh", 7*60*60)
	var joined []time.Time
	for _, group := range []struct {
		readers int
		moment  time.Time
	}{
		{14, time.Date(2024, time.January, 1, 0, 0, 0, 0, hanoi)},
		{14, time.Date(2024, time.December, 31, 23, 59, 0, 0, hanoi)},
		{7, time.Date(2025, time.January, 1, 0, 0, 0, 0, hanoi)},
	} {
		for range group.readers {
			joined = append(joined, group.moment.UTC())
		}
	}

	return joined
}()

// The Anvil's readers also read The Forge, under the same addresses.
func audience(ctx context.Context) error {
	forge, err := title(ctx, "forge")
	if err != nil {
		return err
	}
	anvil, err := title(ctx, "anvil")
	if err != nil {
		return err
	}

	forgeReaders := subscribers(ctx, forge.ID, 500)
	for index := range launchYear {
		forgeReaders[index].CreatedAt = launchYear[index]
		if forgeReaders[index].ConfirmedAt != nil {
			forgeReaders[index].ConfirmedAt = new(launchYear[index].Add(2 * time.Hour))
		}
	}
	if err := model.InsertMany(ctx, forgeReaders); err != nil {
		return err
	}
	var next *models.Issue
	for i, is := range issues {
		number := int32(i + 1)
		status := models.IssueStatusDraft
		written := -(7 - int(number))
		var sentAt, sendAt *time.Time
		switch {
		case number <= 4:
			status = models.IssueStatusSent
			sentAt = new(at(ctx, -28*(5-int(number)), 1, 0))
			written = -28*(5-int(number)) - 3
		case number == 5:
			status = models.IssueStatusScheduled
			sendAt = new(at(ctx, 3, 1, 0))
		}
		// Each note greets its reader by name.
		intro := `<p>Hi <span data-type="mergeTag" data-id="first_name">{{ First name }}</span>,</p><p>` + is.intro + `</p>`
		created := models.Issue{
			PublicationID: forge.ID,
			Number:        number,
			Subject:       is.subject,
			Preheader:     is.preheaders(),
			Intro:         &intro,
			Sections:      db.NewJSON(sections(is.subject)),
			TrackOpens:    new(number != 3),
			Status:        status,
			SendAt:        sendAt,
			SentAt:        sentAt,
			CreatedAt:     at(ctx, written, 1, 0),
		}
		if i < len(issueReaders) {
			created.Readers, created.Reached = new(issueReaders[i]), new(issueReaders[i])
		}
		if err := leadWith(ctx, &created, is); err != nil {
			return err
		}
		if err := model.Create(ctx, &created); err != nil {
			return err
		}
		if i < len(deliveries) {
			delivery := deliveries[i]
			delivery.IssueID = created.ID
			if err := model.Create(ctx, &delivery); err != nil {
				return err
			}
		}
		if status == models.IssueStatusScheduled {
			next = &created
		}
	}
	if err := planningThread(ctx, next); err != nil {
		return err
	}

	if err := model.InsertMany(ctx, subscribers(ctx, anvil.ID, 60)); err != nil {
		return err
	}
	for i, is := range anvilIssues {
		sent := i == 0
		created := models.Issue{
			PublicationID: anvil.ID,
			Number:        int32(i + 1),
			Subject:       is.subject,
			Preheader:     is.preheaders(),
			Intro:         new("<p>" + is.intro + "</p>"),
			Sections:      db.NewJSON(sections(is.subject)),
			Status:        models.IssueStatusDraft,
			CreatedAt:     at(ctx, -1, 1, 0),
		}
		if sent {
			created.Status = models.IssueStatusSent
			created.SentAt = new(at(ctx, -14, 1, 0))
			created.Readers, created.Reached = new(anvilReaders), new(anvilReaders)
			created.CreatedAt = at(ctx, -17, 1, 0)
		}
		if err := leadWith(ctx, &created, is); err != nil {
			return err
		}
		if err := model.Create(ctx, &created); err != nil {
			return err
		}
	}

	publication := admin.Settings{}.Defaults()
	publication.Tagline = new("Software, written well.")
	publication.StructuredData = new(`{"@context":"https://schema.org","@type":"NewsMediaOrganization",` +
		`"name":"The Forge","url":"https://theforge.example"}`)

	return settings.Save(ctx, &publication)
}

func leadWith(ctx context.Context, created *models.Issue, is issue) error {
	var lead models.Leadable
	var err error
	switch {
	case is.post != "":
		var post models.Post
		post, err = model.Query[models.Post]().WhereEq("publication_id", created.PublicationID).WhereEq("title", is.post).First(ctx)
		lead = &post
	case is.meetup != "":
		var meetup models.Meetup
		meetup, err = model.Query[models.Meetup]().WhereEq("title", is.meetup).First(ctx)
		lead = &meetup
	default:
		return nil
	}
	if err != nil {
		return err
	}
	model.Associate(created, lead)

	return nil
}

func planningThread(ctx context.Context, next *models.Issue) error {
	admin, err := member(ctx, "test@example.com")
	if err != nil {
		return err
	}
	editor, err := member(ctx, "editor@example.com")
	if err != nil {
		return err
	}
	key := strconv.FormatInt(next.ID, 10)
	lead, err := message(ctx, "issues", key, admin.ID,
		"The Hanoi meetup is confirmed. @Minh Nguyen, can we lead with its WebAssembly story?",
		[]int64{editor.ID}, "", at(ctx, -2, 2, 0))
	if err != nil {
		return err
	}
	_, err = message(ctx, "issues", key, editor.ID,
		"Yes. I'll move the sponsor below it and keep the year in review for the last issue.",
		[]int64{}, lead, at(ctx, -2, 4, 0))

	return err
}

// How many readers join on a day, by how long ago it was in the 28 days between
// two issues: most as one goes out and readers pass it on, and some more with a
// big story.
var signUps = [28]int{5, 2, 1, 0, 2, 2, 1, 0, 0, 1, 4, 2, 1, 1, 0, 1, 1, 1, 3, 1, 0, 1, 1, 0, 2, 3, 4, 5}

// How many days ago each of 500 readers joined, the newest first: fewer the
// longer ago.
func joinedDaysAgo() []int {
	days := []int{}
	for day := 1; len(days) < 500; day++ {
		for range (signUps[day%28]*(730-day) + 365) / 730 {
			days = append(days, day)
		}
	}

	return days
}

// Most are subscribed, and the newest are last.
func subscribers(ctx context.Context, publication int64, count int) []models.Subscriber {
	rows := make([]models.Subscriber, count)
	daysAgo := joinedDaysAgo()
	for index := range rows {
		// Past the first 40, whom the HTTP cases find by name, the names come in no order.
		named := index
		if index >= 40 {
			named = 40 + (index-40)*187%460
		}
		first, last := firstNames[named%20], lastNames[named/20]
		status := models.SubscriberStatusSubscribed
		switch {
		case index%10 == 1:
			status = models.SubscriberStatusUnsubscribed
		case index%10 == 3:
			status = models.SubscriberStatusPending
		case index%10 == 7 && index%4 == 3:
			status = models.SubscriberStatusBounced
		}
		editions := index%15 + 1
		interests := []string{}
		for bit, edition := range models.Editions {
			if editions&(1<<bit) != 0 {
				interests = append(interests, edition.Key)
			}
		}
		joined := at(ctx, -daysAgo[499-index], index%14+1, index%60)
		row := models.Subscriber{
			PublicationID: publication,
			Email:         fmt.Sprintf("%s.%s@example.net", strings.ToLower(first), strings.ToLower(last)),
			FirstName:     first,
			Status:        status,
			Interests:     db.NewJSON(interests),
			Locale:        "vi",
			Source:        "website",
			CreatedAt:     joined,
		}
		if index%17 != 0 {
			row.LastName = &last
		}
		if index%3 == 0 {
			row.Locale = "en"
		}
		switch index % 7 {
		case 0:
			row.Source = "import"
		case 1:
			row.Source = "panel"
		}
		if status != models.SubscriberStatusPending {
			row.ConfirmedAt = new(joined.Add(2 * time.Hour))
		}
		rows[index] = row
	}

	return rows
}

func sections(subject string) []models.IssueSection {
	return []models.IssueSection{
		{Type: models.IssueSectionHeading, Data: models.HeadingBlock{Content: subject}},
		{Type: models.IssueSectionStory, Data: models.StoryBlock{
			Title:   subject + ": the full story",
			Summary: "The week's lead story, from the magazine.",
			URL:     "https://example.com/posts",
		}},
		{Type: models.IssueSectionStory, Data: models.StoryBlock{
			Title:   "From the community",
			Summary: "What readers built, asked and shared.",
			URL:     "https://example.com/community",
		}},
		{Type: models.IssueSectionSponsor, Data: models.SponsorBlock{
			Name:  "Anvil Cloud",
			URL:   "https://example.com/anvil-cloud",
			Blurb: "Hosting for teams who ship on Fridays.",
		}},
	}
}
