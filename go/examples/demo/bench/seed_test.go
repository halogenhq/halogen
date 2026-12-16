//go:build bench

package bench

import (
	"context"
	"fmt"
	"strings"
	"time"

	"go.laravel.com/db"
	"go.laravel.com/model"

	"demo/models"
)

// The rows of rust/examples/demo/benches/panel/seed.rs, value for value: each
// follows from its index alone, so a scale grows from the one before it.

const (
	// Rows per insert.
	batch = 1_000
	// The rows' dates spread over the three years before the run.
	spreadSeconds = 3 * 365 * 24 * 3600
)

var (
	firstNames = []string{
		"Anh", "Binh", "Chau", "Dao", "Giang", "Hieu", "Huong", "Khanh", "Linh", "Long", "Mai", "Nam", "Nhung", "Phuc",
		"Quynh", "Tam", "Thao", "Trang", "Viet", "Yen",
	}
	lastNames = []string{
		"Nguyen", "Tran", "Le", "Pham", "Hoang", "Huynh", "Phan", "Vu", "Vo", "Dang", "Bui", "Do", "Ho", "Ngo", "Duong",
		"Ly", "Tan", "Lim", "Wong", "Singh", "Kumar", "Silva", "Garcia", "Muller", "Smith",
	}
	subjects = []string{
		"Rust", "PostgreSQL", "React", "WebAssembly", "Kubernetes", "TypeScript", "SQLite", "Tokio", "accessibility",
		"observability", "Laravel", "MySQL", "Inertia", "Tailwind", "Redis", "gRPC", "Linux", "Vite", "OAuth", "Docker",
	}
	angles = []string{
		"{} in production",
		"A field guide to {}",
		"What's new in {}",
		"Testing {} the hard way",
		"{} for the rest of us",
		"Scaling {} past a million rows",
		"Ten mistakes we made with {}",
		"Why we moved to {}",
		"{}: a year in review",
		"Debugging {} at 3 a.m.",
	}
	remarks = []string{
		"Thanks, this saved me an afternoon.",
		"Could you share the benchmark's setup? I'd like to run it on our hardware.",
		"We hit the same issue last spring and ended up with a very similar fix.",
		"The second example doesn't compile for me on the latest release.",
		"Great write-up. A follow-up on deployment would be welcome.",
		"How does this compare with the approach from last month's issue?",
	}
)

// grow inserts The Forge's subscribers, posts and comments up to rows of each,
// over what the database holds.
func grow(ctx context.Context, forge int64, rows int) error {
	now := time.Now().Unix()
	readers, err := model.Query[models.Subscriber]().WhereEq("publication_id", forge).Count(ctx)
	if err != nil {
		return err
	}
	if err := fill(ctx, readers, rows, func(index uint64) models.Subscriber { return subscriber(forge, index, now) }); err != nil {
		return err
	}

	ours := func() *model.Builder[models.Post] {
		return model.Query[models.Post]().WhereEq("publication_id", forge)
	}
	articles, err := ours().Count(ctx)
	if err != nil {
		return err
	}
	writers, err := model.Query[models.User]().OrderBy("id").Pluck[int64](ctx, "id")
	if err != nil {
		return err
	}
	sections, err := model.Query[models.Category]().WhereEq("publication_id", forge).OrderBy("id").Pluck[int64](ctx, "id")
	if err != nil {
		return err
	}
	if err := fill(ctx, articles, rows, func(index uint64) models.Post { return post(forge, index, writers, sections, now) }); err != nil {
		return err
	}

	said, err := model.Query[models.Comment]().HasWhere("post", func(post *model.Builder[models.Post]) *model.Builder[models.Post] {
		return post.WhereEq("publication_id", forge)
	}).Count(ctx)
	if err != nil {
		return err
	}
	if said < rows {
		on, err := ours().OrderBy("id").Pluck[int64](ctx, "id")
		if err != nil {
			return err
		}
		if err := fill(ctx, said, rows, func(index uint64) models.Comment { return comment(index, on, now) }); err != nil {
			return err
		}
	}

	// The planner's statistics, as a database that grew over time has them.
	conn := db.From(ctx)
	analyze := "analyze"
	switch conn.Dialect() {
	case db.MySQL, db.MariaDB:
		analyze = "analyze table subscribers, posts, comments"
	case db.Postgres:
		// Until a vacuum, new rows wait in a GIN index's pending list, which costs the index its place in a plan.
		analyze = "vacuum analyze"
	}
	_, err = conn.Exec(ctx, analyze)

	return err
}

func fill[T any](ctx context.Context, from, to int, row func(index uint64) T) error {
	for start := from; start < to; start += batch {
		rows := make([]T, 0, batch)
		for index := start; index < min(start+batch, to); index++ {
			rows = append(rows, row(uint64(index)))
		}
		if err := model.InsertMany(ctx, rows); err != nil {
			return err
		}
	}

	return nil
}

// Most confirmed and subscribed, as the list opens on, and the others pending,
// gone or bounced.
func subscriber(publication int64, index uint64, now int64) models.Subscriber {
	hash := mix(index)
	first, last := pick(firstNames, hash), pick(lastNames, hash>>8)
	joined := ago(now, hash>>16)
	reader := models.Subscriber{
		PublicationID: publication,
		Email:         fmt.Sprintf("%s.%s.%d@bench.example.org", strings.ToLower(first), strings.ToLower(last), index),
		FirstName:     first,
		Status:        models.SubscriberStatusSubscribed,
		Interests:     db.JSON[[]string]{V: []string{pick(models.Editions, hash>>20).Key}},
		Locale:        "vi",
		Source:        "website",
		CreatedAt:     joined,
	}
	// Not the name's bits: each status would fill a stretch of the index by
	// address, which starts with the name.
	switch place := (hash >> 32) % 20; {
	case place < 2:
		reader.Status = models.SubscriberStatusUnsubscribed
	case place < 5:
		reader.Status = models.SubscriberStatusPending
	case place == 5:
		reader.Status = models.SubscriberStatusBounced
	}
	if (hash>>12)%17 != 0 {
		reader.LastName = &last
	}
	if hash%3 == 0 {
		reader.Locale = "en"
	}
	if reader.Status != models.SubscriberStatusPending {
		reader.ConfirmedAt = new(joined.Add(2 * time.Hour))
	}

	return reader
}

// By one of the staff, half of them published, most of them filed in a section.
func post(publication int64, index uint64, writers, sections []int64, now int64) models.Post {
	hash := mix(index ^ 0x5eed0f9057)
	subject := pick(subjects, hash)
	title := fmt.Sprintf("%s, part %d", strings.ReplaceAll(pick(angles, hash>>8), "{}", subject), index/200+1)
	created := ago(now, hash>>16)
	article := models.Post{
		PublicationID: publication,
		UserID:        pick(writers, hash>>24),
		Title:         title,
		Slug:          fmt.Sprintf("bench-%d", index),
		Excerpt:       new(fmt.Sprintf("How the team behind The Forge works with %s, and what it learned on the way.", subject)),
		Content: new(fmt.Sprintf("<p>%s.</p><h2>Where to start</h2><p>Begin with the smallest change that teaches you something "+
			"about %s, measure it, and keep the notes: the next person to touch it will thank you. Most of "+
			"what we learned came from reading the source, not the release notes.</p><p>Next time, the parts we "+
			"left out.</p>", title, subject)),
		Stage:       []models.Stage{models.StagePitch, models.StageDraft, models.StageInReview}[(hash>>4)%3],
		Published:   hash%2 == 0,
		Visibility:  models.VisibilityPublic,
		ReadingTime: new(int32(4 + hash%15)),
		CreatedAt:   created,
	}
	if article.Published {
		article.Stage = models.StageReady
		article.PublishedAt = new(created.Add(24 * time.Hour))
	}
	if (hash>>28)%9 != 0 {
		article.CategoryID = new(pick(sections, hash>>32))
	}

	return article
}

// Most approved, some awaiting moderation, a few spam.
func comment(index uint64, posts []int64, now int64) models.Comment {
	hash := mix(index ^ 0xc0ffee)
	first, last := pick(firstNames, hash), pick(lastNames, hash>>8)
	remark := models.Comment{
		PostID:      pick(posts, hash>>16),
		AuthorName:  first + " " + last,
		AuthorEmail: fmt.Sprintf("%s.%d@bench.example.org", strings.ToLower(first), index),
		Body:        pick(remarks, hash>>12),
		Status:      models.CommentStatusApproved,
		IPAddress:   new(fmt.Sprintf("203.0.113.%d", hash%250+1)),
		CreatedAt:   ago(now, hash>>24),
	}
	switch place := hash % 10; {
	case place < 3:
		remark.Status = models.CommentStatusPending
	case place == 9:
		remark.Status = models.CommentStatusSpam
	}

	return remark
}

func ago(now int64, hash uint64) time.Time {
	return time.Unix(now-int64(hash%spreadSeconds), 0).UTC()
}

func pick[T any](items []T, hash uint64) T {
	return items[hash%uint64(len(items))]
}

// SplitMix64: an index's well-spread hash.
func mix(index uint64) uint64 {
	hash := index + 0x9e3779b97f4a7c15
	hash = (hash ^ (hash >> 30)) * 0xbf58476d1ce4e5b9
	hash = (hash ^ (hash >> 27)) * 0x94d049bb133111eb

	return hash ^ (hash >> 31)
}
