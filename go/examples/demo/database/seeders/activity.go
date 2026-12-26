package seeders

import (
	"context"
	"encoding/json/jsontext"
	"encoding/json/v2"
	"fmt"
	"strconv"
	"time"

	"go.laravel.com/db"
	"go.laravel.com/model"

	"halogenhq.dev/halogen"

	"demo/models"
)

// edit is what a write changed of a field. The field's new value is what the
// record holds, unless a later write changed it again.
type edit struct {
	field    string
	old, new any
}

type entry struct {
	days, hour, minute int
	by                 models.User
	// Nil for a login or a logout, which is under no title.
	under    *models.Publication
	event    string
	resource string
	key      any
	title    string
	record   any
	edits    []edit
	// Whether it's one of the records of a bulk action, with the entries of its minute.
	bulk bool
}

// The staff's last week, oldest first, as the panel logs it: the newest entry
// of a field says what its record holds.
func activity(ctx context.Context) error {
	var people [4]models.User
	for i, email := range []string{"test@example.com", "editor@example.com", "author@example.com", "moderator@example.com"} {
		var err error
		if people[i], err = member(ctx, email); err != nil {
			return err
		}
	}
	linh, minh, an, chi := people[0], people[1], people[2], people[3]
	forge, err := title(ctx, "forge")
	if err != nil {
		return err
	}
	anvil, err := title(ctx, "anvil")
	if err != nil {
		return err
	}
	var posts [4]models.Post
	for i, headline := range []string{
		"The case for property-based testing", "The case for query planning", "The case for open-source funding", "The case for TypeScript 6",
	} {
		if posts[i], err = model.Query[models.Post]().WhereEq("title", headline).First(ctx); err != nil {
			return err
		}
	}
	testing, planning, funding, typescript := posts[0], posts[1], posts[2], posts[3]
	praise, err := model.Query[models.Comment]().WhereEq("post_id", testing.ID).OrderBy("id").Get(ctx)
	if err != nil {
		return err
	}
	spam, err := model.Query[models.Comment]().WhereEq("post_id", planning.ID).OrderBy("id").First(ctx)
	if err != nil {
		return err
	}
	riscv, err := model.Query[models.Tag]().WhereEq("publication_id", anvil.ID).WhereEq("name", "RISC-V").First(ctx)
	if err != nil {
		return err
	}
	loft, err := model.Query[models.Venue]().WhereEq("name", "The Forge Loft").First(ctx)
	if err != nil {
		return err
	}
	next, err := model.Query[models.Issue]().WhereEq("publication_id", forge.ID).WhereEq("number", 5).First(ctx)
	if err != nil {
		return err
	}
	firmware, err := model.Query[models.Issue]().WhereEq("publication_id", anvil.ID).WhereEq("number", 2).First(ctx)
	if err != nil {
		return err
	}

	approved := []edit{{"status", models.CommentStatusPending, models.CommentStatusApproved}}
	submitted := []edit{{"stage", models.StageDraft, models.StageInReview}}
	entries := []entry{
		{days: -7, hour: 2, minute: 10, by: chi, under: &forge, event: "approve", resource: "comments", key: praise[0].ID, title: commentTitle(praise[0], testing), edits: approved},
	}
	for _, comment := range praise[2:] {
		entries = append(entries, entry{
			days: -7, hour: 8, minute: 30, by: chi, under: &forge, event: "approve-selected", resource: "comments", key: comment.ID,
			title: commentTitle(comment, testing), edits: approved, bulk: true,
		})
	}
	const headline = "Why open source needs funding"
	entries = append(entries,
		entry{days: -6, hour: 2, minute: 40, by: minh, under: &anvil, event: "updated", resource: "tags", key: riscv.ID, title: riscv.Name, record: riscv, edits: []edit{
			{field: "handle", old: "risc-v"},
		}},
		entry{days: -6, hour: 7, minute: 15, by: linh, under: &forge, event: "page_saved", resource: "website/settings", edits: []edit{
			{"tagline", "Software, made by the people who make it.", "Software, written well."},
		}},
		entry{days: -5, hour: 9, by: minh, under: &forge, event: "submit-for-review", resource: "posts", key: planning.ID, title: planning.Title, edits: submitted},
		entry{days: -4, hour: 1, minute: 52, by: linh, event: "logged_in", edits: []edit{{"ip", nil, "192.0.2.10"}}},
		entry{days: -4, hour: 2, by: linh, under: &forge, event: "publish", resource: "posts", key: planning.ID, title: planning.Title, record: planning, edits: []edit{
			{field: "stage", old: models.StageInReview}, {field: "published", old: false}, {field: "published_at"},
		}},
		entry{days: -4, hour: 9, minute: 10, by: chi, under: &forge, event: "mark-as-spam", resource: "comments", key: spam.ID, title: commentTitle(spam, planning), record: spam, edits: []edit{
			{field: "status", old: models.CommentStatusPending},
		}},
		entry{days: -3, hour: 3, by: linh, under: &forge, event: "created", resource: "posts", key: funding.ID, title: headline, record: funding, edits: []edit{
			{field: "title", new: headline}, {field: "excerpt", new: "Maintainers can't live on stars."}, {field: "content"}, {field: "category_id"},
			{field: "reading_time"}, {field: "stage", new: models.StageDraft}, {field: "published"}, {field: "visibility"}, {field: "comments_enabled"}, {field: "featured"},
		}},
		entry{days: -3, hour: 9, by: linh, under: &forge, event: "submit-for-review", resource: "posts", key: funding.ID, title: headline, edits: submitted},
		entry{days: -3, hour: 10, minute: 20, by: minh, under: &forge, event: "updated", resource: "posts", key: funding.ID, title: funding.Title, record: funding, edits: []edit{
			{field: "title", old: headline}, {field: "excerpt", old: "Maintainers can't live on stars."}, {field: "reviewer_id"}, {field: "stage", old: models.StageInReview},
		}},
		entry{days: -3, hour: 10, minute: 20, by: minh, under: &forge, event: "reindexed", resource: "posts", key: funding.ID, title: funding.Title},
		entry{days: -2, hour: 1, by: linh, under: &forge, event: "created", resource: "issues", key: next.ID, title: next.Subject, record: next, edits: []edit{
			{field: "number"}, {field: "subject"}, {field: "preheader", new: map[string]string{"en": "Next week in Hanoi"}}, {field: "lead_type"}, {field: "lead_id"},
			{field: "intro"}, {field: "sections"}, {field: "track_opens"}, {field: "status", new: models.IssueStatusDraft},
		}},
		entry{days: -2, hour: 4, minute: 30, by: minh, under: &forge, event: "updated", resource: "issues", key: next.ID, title: next.Subject, record: next, edits: []edit{
			{field: "preheader", old: map[string]string{"en": "Next week in Hanoi"}}, {field: "status", old: models.IssueStatusDraft}, {field: "send_at"},
		}},
		entry{days: -2, hour: 4, minute: 40, by: minh, under: &forge, event: "send-test-issue", resource: "issues", key: next.ID, title: next.Subject},
		entry{days: -2, hour: 7, by: minh, under: &forge, event: "deleted", resource: "media", key: "hanoi-meetup-blurred.jpg", title: "hanoi-meetup-blurred.jpg", edits: []edit{
			{field: "name", old: "hanoi-meetup-blurred.jpg"},
		}},
		entry{days: -1, hour: 1, by: linh, under: &anvil, event: "created", resource: "issues", key: firmware.ID, title: firmware.Subject, record: firmware, edits: []edit{
			{field: "number"}, {field: "subject"}, {field: "preheader"}, {field: "intro"}, {field: "sections"}, {field: "track_opens"}, {field: "status"},
		}},
		entry{days: -1, hour: 2, minute: 30, by: chi, under: &forge, event: "updated", resource: "venues", key: loft.ID, title: loft.Name, record: loft, edits: []edit{
			{field: "capacity", old: 60}, {field: "amenities", old: []models.Amenity{models.AmenityWifi, models.AmenityProjector}},
		}},
		entry{days: -1, hour: 4, by: an, under: &forge, event: "updated", resource: "posts", key: typescript.ID, title: typescript.Title, record: typescript, edits: []edit{
			{field: "excerpt", old: "What TypeScript 6 brings, and what it breaks."},
		}},
		entry{days: -1, hour: 4, by: an, under: &forge, event: "reindexed", resource: "posts", key: typescript.ID, title: typescript.Title},
		entry{days: -1, hour: 10, minute: 31, by: chi, event: "logged_out"},
	)
	for i, e := range entries {
		if err := e.write(ctx, i); err != nil {
			return err
		}
	}

	return nil
}

// Chi reads the panel in Vietnamese, in which her entries name the comments.
func commentTitle(comment models.Comment, post models.Post) string {
	return "Bình luận của " + comment.AuthorName + " về " + post.Title
}

// It writes the table's row itself, as message does. The log reads its entries by their keys, so those of one minute
// are a millisecond apart.
func (e entry) write(ctx context.Context, place int) error {
	createdAt := at(ctx, e.days, e.hour, e.minute)
	changes, err := e.changes()
	if err != nil {
		return err
	}
	row := db.Values{
		"id":            ulidAt(createdAt.Add(time.Duration(place) * time.Millisecond)),
		"user_id":       strconv.FormatInt(e.by.ID, 10),
		"panel":         "/admin",
		"resource":      optional(e.resource),
		"record_key":    nil,
		"record_title":  optional(e.title),
		"event":         e.event,
		"batch":         nil,
		"tenant":        nil,
		"origin":        nil,
		"changes":       db.NewJSON(changes),
		"restored_from": nil,
		"created_at":    createdAt,
	}
	if e.key != nil {
		row["record_key"] = fmt.Sprint(e.key)
	}
	if e.bulk {
		row["batch"] = ulidAt(createdAt)
	}
	if e.under != nil {
		row["tenant"] = strconv.FormatInt(e.under.ID, 10)
	}

	return db.Table("activity_log").Insert(ctx, row)
}

func (e entry) changes() ([]halogen.FieldChange, error) {
	held := map[string]jsontext.Value{}
	if e.record != nil {
		record, err := json.Marshal(e.record)
		if err != nil {
			return nil, err
		}
		if err := json.Unmarshal(record, &held); err != nil {
			return nil, err
		}
	}
	changes := make([]halogen.FieldChange, len(e.edits))
	for i, change := range e.edits {
		before, err := json.Marshal(change.old)
		if err != nil {
			return nil, err
		}
		after, err := json.Marshal(change.new)
		if err != nil {
			return nil, err
		}
		if value, ok := held[change.field]; ok && change.new == nil {
			after = value
		}
		changes[i] = halogen.FieldChange{Field: change.field, Old: before, New: after}
	}

	return changes, nil
}
