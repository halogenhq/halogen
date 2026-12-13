package seeders

import (
	"context"
	"fmt"
	"slices"
	"strconv"
	"time"
	"unicode"
	"unicode/utf8"

	"go.laravel.com/date"
	"go.laravel.com/db"
	"go.laravel.com/model"
	"go.laravel.com/storage"

	"halogenhq.dev/halogen/schema"

	"demo/models"
	"redirects"
)

// section is a section of the seed: its name, its parent's and its accent,
// parents first.
type section struct {
	name   string
	parent string
	color  string
}

var categories = []section{
	{"News", "", "#1d4ed8"},
	{"Releases", "News", "#0891b2"},
	{"Industry", "News", "#7c3aed"},
	{"Tutorials", "", "#16a34a"},
	{"Databases", "Tutorials", "#0d9488"},
	{"Web", "Tutorials", "#ea580c"},
	{"Opinion", "", "#db2777"},
}

// tag is a tag of the seed: its name and handle.
type tag struct {
	name   string
	handle string
}

var tags = []tag{
	{"Rust", "rust"},
	{"Laravel", "laravel"},
	{"React", "react"},
	{"PostgreSQL", "postgresql"},
	{"TypeScript", "typescript"},
	{"WebAssembly", "webassembly"},
	{"Security", "security"},
	{"Performance", "performance"},
	{"Testing", "testing"},
	{"DevOps", "devops"},
	{"Accessibility", "accessibility"},
	{"Open Source", "opensource"},
}

// subject is what the magazine writes about: the subject, its section and
// subsection, and its tags.
type subject struct {
	name       string
	section    string
	subsection string
	tags       []string
}

var subjects = []subject{
	{"Rust 1.92", "News", "Releases", []string{"Rust"}},
	{"Laravel for Rust", "News", "Releases", []string{"Rust", "Laravel"}},
	{"React 19", "Tutorials", "Web", []string{"React", "TypeScript"}},
	{"PostgreSQL 18", "Tutorials", "Databases", []string{"PostgreSQL", "Performance"}},
	{"TypeScript 6", "News", "Releases", []string{"TypeScript"}},
	{"WebAssembly components", "Tutorials", "Web", []string{"WebAssembly", "Rust"}},
	{"supply-chain security", "News", "Industry", []string{"Security", "Open Source"}},
	{"accessible forms", "Tutorials", "Web", []string{"Accessibility", "React"}},
	{"property-based testing", "Tutorials", "", []string{"Testing", "Rust"}},
	{"zero-downtime deploys", "Opinion", "", []string{"DevOps"}},
	{"query planning", "Tutorials", "Databases", []string{"PostgreSQL", "Performance"}},
	{"open-source funding", "Opinion", "", []string{"Open Source"}},
}

var anvilCategories = []section{
	{"News", "", "#c2410c"},
	{"Boards", "", "#4d7c0f"},
	{"Teardowns", "Boards", "#a16207"},
	{"Firmware", "", "#0369a1"},
}

var anvilTags = []tag{
	{"Rust", "rust"},
	{"Embedded", "embedded"},
	{"RISC-V", "riscv"},
	{"ESP32", "esp32"},
	{"KiCad", "kicad"},
}

// story is a post of The Anvil.
type story struct {
	title      string
	teaser     string
	section    string
	subsection string
	tags       []string
	published  bool
}

// anvilPosts are The Anvil's posts, oldest first: four out, and two in
// review.
var anvilPosts = []story{
	{
		"Rust on the ESP32-C6, a field guide", "From a blinking LED to Wi-Fi, without leaving Rust.",
		"Firmware", "", []string{"Rust", "ESP32", "Embedded"}, true,
	},
	{
		"RISC-V boards worth buying this year", "Six boards on our bench, and the two we'd buy again.",
		"Boards", "", []string{"RISC-V"}, true,
	},
	{
		"Inside a mechanical keyboard's controller",
		"We opened one up to see what runs between the switch and the USB port.",
		"Boards", "Teardowns", []string{"Embedded"}, true,
	},
	{
		"KiCad 10: what changed", "The differences that matter for a two-layer board, and the ones you can skip.",
		"News", "", []string{"KiCad"}, true,
	},
	{
		"Async firmware with Embassy in practice",
		"What changes when async Rust meets a microcontroller with 400 KB of RAM.",
		"Firmware", "", []string{"Rust", "Embedded"}, false,
	},
	{
		"Updating firmware over the air, safely", "Two slots, a signature and a way back for a device in the field.",
		"Firmware", "", []string{"ESP32", "Embedded"}, false,
	},
}

// angles are how a headline frames its subject, with the teaser under it.
var angles = [][2]string{
	{"%s in practice", "What changes when %s meets a real codebase, and what doesn't."},
	{"A field guide to %s", "Everything a working team needs to know about %s, in one place."},
	{"Lessons from a year of %s", "Twelve months of %s in production, told by the people who ran it."},
	{"%s: what changed", "The differences that matter in %s, and the ones you can skip."},
	{"The case for %s", "Why The Forge thinks %s deserves your next sprint."},
}

// writers are the writers, in the order their posts rotate.
var writers = []string{"author@example.com", "contributor@example.com", "editor@example.com", "test@example.com"}

// ArticleImages puts the meetup photos on the newsroom's private disk.
func ArticleImages(ctx context.Context) error {
	for i, name := range []string{"room", "crowd"} {
		image, err := media.ReadFile(fmt.Sprintf("media/venues/hanoi-%d.jpg", i+1))
		if err != nil {
			return err
		}
		if err := storage.Use("local").Put(ctx, "posts/hanoi-meetup-"+name+".jpg", image); err != nil {
			return err
		}
	}
	return nil
}

// covers are the paths of the licensed covers on the private local disk.
var covers = []string{
	"covers/rust-release.jpg",
	"covers/postgres-tuning.jpg",
	"covers/react-server.jpg",
	"covers/hanoi-meetup.jpg",
}

// reader is a reader who comments: their name and their address's handle.
type reader struct {
	name   string
	handle string
}

var readers = []reader{
	{"Thu Ha Nguyen", "thuha.nguyen"},
	{"Quang Bui", "quang.bui"},
	{"Mai Anh Dang", "maianh.dang"},
	{"Tuan Vu", "tuan.vu"},
	{"Lan Phan", "lan.phan"},
	{"Khoa Truong", "khoa.truong"},
	{"Ngoc Lam", "ngoc.lam"},
	{"Duc Ho", "duc.ho"},
	{"Hoa Ngo", "hoa.ngo"},
	{"Son Duong", "son.duong"},
	{"Priya Raman", "priya.raman"},
	{"Wei Lin Tan", "weilin.tan"},
	{"Somchai Prasert", "somchai.prasert"},
	{"Aisha Rahman", "aisha.rahman"},
	{"Marco Rossi", "marco.rossi"},
	{"Hana Sato", "hana.sato"},
	{"Lucas Martin", "lucas.martin"},
	{"Grace Lim", "grace.lim"},
	{"Arjun Mehta", "arjun.mehta"},
	{"Sofia Costa", "sofia.costa"},
}

var remarks = []string{
	"Great write-up. We hit the same issue last month and ended up with almost the same fix.",
	"Could you share the benchmark setup? I'd like to run it on our hardware.",
	"This finally made it click for me, thank you.",
	"One nit: the second example needs `--release`, or the numbers look much worse:\n\n```sh\ncargo bench --release\n```",
	"We tried this in production and rolled it back. Happy to write up why.",
	"Is there a Vietnamese translation planned? My team would love to read it.",
	"The section on **error handling** is the best summary I've seen.",
	"How does this compare with what the previous release did?",
	"Bookmarked. Sending it to the whole team.",
	"Small typo in the third paragraph, otherwise spot on.",
}

var spam = []string{
	"Buy cheap followers now!!! Visit our site for the best deals.",
	"Make $5000 a week from home, no experience needed, click here.",
}

// postPath is where the website serves a post, before its slug, which the
// Redirects plugin's old links lead to.
const postPath = "/posts/"

// newsroom seeds the newsroom of The Forge: the sections, their editors'
// beats, the tags, 60 posts across the writers (30 of them published, some
// with licensed covers), a post's review thread, 150 comments in the
// moderation queue and the old links that the Redirects plugin keeps; then
// The Anvil's own sections, tags, posts and comments, after The Forge's,
// whose keys stay those of a seed with one title.
func newsroom(ctx context.Context) error {
	forge, err := title(ctx, "forge")
	if err != nil {
		return err
	}
	sections, err := createSections(ctx, forge.ID, categories)
	if err != nil {
		return err
	}
	editor, err := member(ctx, "editor@example.com")
	if err != nil {
		return err
	}
	admin, err := member(ctx, "test@example.com")
	if err != nil {
		return err
	}
	if err := model.Attach(ctx, &editor, "categories", sections["News"], sections["Tutorials"]); err != nil {
		return err
	}
	tagIDs, err := createTags(ctx, forge.ID, tags)
	if err != nil {
		return err
	}
	if err := store(ctx, "local", covers...); err != nil {
		return err
	}

	if err := ArticleImages(ctx); err != nil {
		return err
	}

	team := make([]models.User, len(writers))
	for i, email := range writers {
		if team[i], err = member(ctx, email); err != nil {
			return err
		}
	}
	var published []models.Post
	for index := range 60 {
		p := post(ctx, index, forge.ID, team, &editor, &admin, sections)
		if err := model.Create(ctx, &p); err != nil {
			return err
		}
		if err := attachTags(ctx, &p, tagIDs, subjects[index%len(subjects)].tags); err != nil {
			return err
		}
		if p.Published {
			published = append(published, p)
		}
	}

	if err := model.InsertMany(ctx, comments(150, published)); err != nil {
		return err
	}

	// Three published posts were retitled once they ran, and the website's
	// feed moved.
	for _, p := range published[:3] {
		to := postPath + p.Slug
		redirect := redirects.Redirect{PostID: &p.ID, FromPath: to + "-first-look", ToPath: to}
		if err := model.Create(ctx, &redirect); err != nil {
			return err
		}
	}
	feed := redirects.Redirect{FromPath: "/rss", ToPath: "/feed", Status: redirects.StatusPermanentRedirect}
	if err := model.Create(ctx, &feed); err != nil {
		return err
	}

	// The moderator opens The Forge's comments on their spam sweep, the
	// newest first and ungrouped, and the editor shares The Forge's tutorials
	// of the week, by stage, with the newsroom. Each title keeps its own
	// views, so The Anvil's lists offer neither.
	moderator, err := member(ctx, "moderator@example.com")
	if err != nil {
		return err
	}
	panel := "/admin/" + strconv.FormatInt(forge.ID, 10)
	views := []models.SavedView{
		{
			UserID:    moderator.ID,
			Panel:     panel,
			Resource:  "comments",
			Name:      "My spam sweep",
			State:     db.NewJSON(schema.TableState{Query: "tab=spam&group="}),
			IsDefault: true,
		},
		{
			// The HTTP cases name the shared view by its key.
			ID:       "01JFG7Q6TTWEEKSTVT0R1A1S00",
			UserID:   editor.ID,
			Panel:    panel,
			Resource: "posts",
			Name:     "This week's tutorials",
			State:    db.NewJSON(schema.TableState{Query: fmt.Sprintf("group=stage&filter%%5Bcategory%%5D=%d", sections["Tutorials"])}),
			Shared:   true,
		},
	}
	for i := range views {
		if err := model.Create(ctx, &views[i]); err != nil {
			return err
		}
	}

	if err := reviewThread(ctx, &editor, &admin); err != nil {
		return err
	}

	return anvil(ctx, &editor, &admin)
}

// createSections creates a title's sections, parents first, and returns
// their keys by name.
func createSections(ctx context.Context, publication int64, sections []section) (map[string]int64, error) {
	ids := make(map[string]int64, len(sections))
	for i, s := range sections {
		category := models.Category{
			PublicationID: publication,
			Name:          s.name,
			Slug:          models.Slug(s.name),
			Color:         &s.color,
			Position:      int32(i + 1),
		}
		if parent, ok := ids[s.parent]; ok {
			category.ParentID = &parent
		}
		if err := model.Create(ctx, &category); err != nil {
			return nil, err
		}
		ids[s.name] = category.ID
	}

	return ids, nil
}

// createTags creates a title's tags and returns their keys by name.
func createTags(ctx context.Context, publication int64, tags []tag) (map[string]int64, error) {
	ids := make(map[string]int64, len(tags))
	for _, t := range tags {
		created := models.Tag{PublicationID: publication, Name: t.name, Handle: t.handle}
		if err := model.Create(ctx, &created); err != nil {
			return nil, err
		}
		ids[t.name] = created.ID
	}

	return ids, nil
}

// attachTags tags p with names, in the order the title created its tags.
func attachTags(ctx context.Context, p *models.Post, ids map[string]int64, names []string) error {
	keys := make([]int64, 0, len(names))
	for _, name := range names {
		keys = append(keys, ids[name])
	}
	slices.Sort(keys)

	return model.Attach(ctx, p, "tags", keys...)
}

// post returns the index-th post of The Forge: its subject and angle, writer,
// stage and dates follow from index, so that each writer has published posts
// and drafts, and half of all posts are published.
func post(
	ctx context.Context,
	index int,
	publication int64,
	team []models.User,
	editor, admin *models.User,
	sections map[string]int64,
) models.Post {
	subject := subjects[index%len(subjects)]
	angle := index / len(subjects)
	title := sentenceCase(fmt.Sprintf(angles[angle][0], subject.name))
	teaser := sentenceCase(fmt.Sprintf(angles[angle][1], subject.name))
	writer := team[index%len(team)]
	published := (index%4+index/4)%2 == 0
	stage := models.StageInReview
	switch {
	case published || index%4 == 3:
		stage = models.StageReady
	case index%4 == 0:
		stage = models.StagePitch
	case index%4 == 1:
		stage = models.StageDraft
	}
	var reviewer *int64
	if stage == models.StageInReview || stage == models.StageReady {
		if writer.ID == editor.ID {
			reviewer = &admin.ID
		} else {
			reviewer = &editor.ID
		}
	}
	daysAgo := 2*(60-index) + 1
	visibility := models.VisibilityPublic
	switch index % 10 {
	case 3:
		visibility = models.VisibilityMembers
	case 7:
		visibility = models.VisibilityPrivate
	}

	// The partner's copy of "A field guide to query planning" came with the
	// script of its plan explorer, which the article keeps as the partner's
	// feed sent it; the View page shows the article without running it.
	embed := ""
	if index == 22 {
		embed = "<script>window.planExplorer = true</script>"
	}
	// A performance post measures before it claims, and a field guide
	// answers its readers' questions.
	benchmarks := ""
	if slices.Contains(subject.tags, "Performance") {
		benchmarks = "<h2>Benchmarks</h2><table><tbody>" +
			"<tr><th><p>Measure</p></th><th><p>Before</p></th><th><p>After</p></th></tr>" +
			"<tr><td><p>p50 latency</p></td><td><p>42 ms</p></td><td><p>18 ms</p></td></tr>" +
			"<tr><td><p>p99 latency</p></td><td><p>310 ms</p></td><td><p>95 ms</p></td></tr>" +
			"</tbody></table>"
	}
	faq := ""
	if angle == 1 {
		faq = "<h2>FAQ</h2>" +
			"<details><summary>Do we need " + subject.name + " today?</summary><div data-type=\"detailsContent\">" +
			"<p>Not before it solves a problem you have; the guide shows how to tell.</p></div></details>" +
			"<details><summary>Where do we start?</summary><div data-type=\"detailsContent\">" +
			"<p>With one service and a measure of what it does today.</p></div></details>"
	}
	// A writer whose post is in review asks its reviewer, by an @-mention,
	// to check it.
	ask := ""
	if reviewer != nil && stage == models.StageInReview {
		name := admin.Name
		if *reviewer == editor.ID {
			name = editor.Name
		}
		ask = fmt.Sprintf("<p><span data-type=\"mention\" data-id=\"%d\" data-label=\"%s\" "+
			"data-mention-suggestion-char=\"@\">@%[2]s</span>, can you check the examples before this runs?</p>",
			*reviewer, name)
	}

	p := models.Post{
		PublicationID: publication,
		UserID:        writer.ID,
		ReviewerID:    reviewer,
		Title:         title,
		Content: new("<p>" + teaser + "</p><h2>Where to start</h2><p>Begin with the smallest change that teaches you " +
			"something about " + subject.name + ".</p>" + benchmarks + faq + ask + embed),
		Excerpt:         &teaser,
		Stage:           stage,
		Published:       published,
		Visibility:      visibility,
		CommentsEnabled: new(index%11 != 5),
		Featured:        published && index%12 == 0,
		ReadingTime:     new(int32(4 + (index*7)%15)),
		CreatedAt:       at(ctx, -daysAgo, 3, 0),
	}
	if id, ok := sections[subject.section]; ok {
		p.CategoryID = &id
	}
	if id, ok := sections[subject.subsection]; ok {
		p.SubcategoryID = &id
	}
	if published {
		p.SEOTitle = &title
		p.PublishedAt = new(at(ctx, 1-daysAgo, 2, 0))
		if index%3 == 0 {
			p.Cover = &covers[index%len(covers)]
			p.CoverLicensed = true
		}
	}
	if index == 2 {
		p.ExpiresOn = new(date.TodayIn(ctx, time.UTC).AddDays(30))
	}
	if writer.Role == models.RoleContributor {
		p.Fee = new(1_500_000 + int64(index%3)*500_000)
	}
	if index%15 == 7 {
		p.CanonicalURL = new("https://blog.example.org/" + models.Slug(title))
	}

	return p
}

// comments returns count comments on posts, each after its post was
// published: of 150, 40 pending, 100 approved and 10 spam.
func comments(count int, posts []models.Post) []models.Comment {
	rows := make([]models.Comment, count)
	for index := range rows {
		p := posts[index%len(posts)]
		status := models.CommentStatusApproved
		body := remarks[index%len(remarks)]
		switch {
		case index%15 == 14:
			status = models.CommentStatusSpam
			body = spam[index%len(spam)]
		case index%15 < 4:
			status = models.CommentStatusPending
		}
		from := p.CreatedAt
		if p.PublishedAt != nil {
			from = *p.PublishedAt
		}
		r := readers[index%len(readers)]
		rows[index] = models.Comment{
			PostID:      p.ID,
			AuthorName:  r.name,
			AuthorEmail: r.handle + "@example.net",
			Body:        body,
			Status:      status,
			IPAddress:   new(fmt.Sprintf("203.0.113.%d", index%250+1)),
			CreatedAt:   from.Add(time.Duration(6*(1+index/30)) * time.Hour),
		}
	}

	return rows
}

// reviewThread seeds the review thread of Bao's "WebAssembly components in
// practice", before it ran: he asks his reviewer about a cut, and the editor
// answers and asks the editor-in-chief, who settles it.
func reviewThread(ctx context.Context, editor, admin *models.User) error {
	writer, err := member(ctx, "contributor@example.com")
	if err != nil {
		return err
	}
	p, err := model.Query[models.Post]().WhereEq("title", "WebAssembly components in practice").First(ctx)
	if err != nil {
		return err
	}
	key := strconv.FormatInt(p.ID, 10)
	ask, err := message(ctx, "posts", key, writer.ID,
		"@Minh Nguyen, the benchmarks run long. Can I cut the cold-start numbers and keep the table?",
		[]int64{editor.ID}, "", at(ctx, -111, 5, 0))
	if err != nil {
		return err
	}
	if _, err := message(ctx, "posts", key, editor.ID,
		"Keep the cold starts, readers ask for them every time. @Linh Tran, shall we cut the intro instead?",
		[]int64{admin.ID}, ask, at(ctx, -111, 7, 0)); err != nil {
		return err
	}
	_, err = message(ctx, "posts", key, admin.ID, "Cut the intro. The table carries the piece.",
		[]int64{}, ask, at(ctx, -111, 9, 0))

	return err
}

// message writes a message by author to the discussion of a record of the
// admin panel, which mentions mentioned, and returns its key: the table's row
// itself, with the moment it was posted and the ULID of that moment, as The
// Forge's Rust edition writes it through its model.
func message(
	ctx context.Context,
	contextType, contextKey string,
	author int64,
	body string,
	mentioned []int64,
	parent string,
	createdAt time.Time,
) (string, error) {
	id := ulidAt(createdAt)
	row := db.Values{
		"id":           id,
		"user_id":      author,
		"panel":        "/admin",
		"context_type": contextType,
		"context_key":  contextKey,
		"parent_id":    nil,
		"body":         body,
		"mentions":     db.NewJSON(mentioned),
		"created_at":   createdAt,
	}
	if parent != "" {
		row["parent_id"] = parent
	}

	return id, db.Table("halogen_discussion_messages").Insert(ctx, row)
}

// anvil seeds The Anvil's newsroom: sections of its own, whose News and
// whose Rust tag share The Forge's names and slugs, its posts by the section
// editor and the editor-in-chief in turn, and its readers' comments.
func anvil(ctx context.Context, editor, admin *models.User) error {
	title, err := title(ctx, "anvil")
	if err != nil {
		return err
	}
	sections, err := createSections(ctx, title.ID, anvilCategories)
	if err != nil {
		return err
	}
	tagIDs, err := createTags(ctx, title.ID, anvilTags)
	if err != nil {
		return err
	}

	var published []models.Post
	for index, s := range anvilPosts {
		writer, reviewer := editor, admin
		if index%2 == 1 {
			writer, reviewer = admin, editor
		}
		daysAgo := 5 * (len(anvilPosts) - index)
		p := models.Post{
			PublicationID: title.ID,
			UserID:        writer.ID,
			ReviewerID:    &reviewer.ID,
			Title:         s.title,
			Excerpt:       &s.teaser,
			Content:       new("<p>" + s.teaser + "</p>"),
			Stage:         models.StageInReview,
			Published:     s.published,
			ReadingTime:   new(int32(6)),
			CreatedAt:     at(ctx, -daysAgo, 3, 0),
		}
		if id, ok := sections[s.section]; ok {
			p.CategoryID = &id
		}
		if id, ok := sections[s.subsection]; ok {
			p.SubcategoryID = &id
		}
		if s.published {
			p.Stage = models.StageReady
			p.PublishedAt = new(at(ctx, 1-daysAgo, 2, 0))
		}
		if err := model.Create(ctx, &p); err != nil {
			return err
		}
		if err := attachTags(ctx, &p, tagIDs, s.tags); err != nil {
			return err
		}
		if p.Published {
			published = append(published, p)
		}
	}

	return model.InsertMany(ctx, comments(12, published))
}

// sentenceCase returns text with its first letter in upper case.
func sentenceCase(text string) string {
	first, size := utf8.DecodeRuneInString(text)

	return string(unicode.ToUpper(first)) + text[size:]
}
