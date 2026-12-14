//go:build bench

// Package bench measures The Forge in Go at the Rust bench's scales: the
// subscribers list that the community team works in, at its defaults,
// searched and sorted, and a page of its readers deleted at once; the posts
// list that the editors work in, at its defaults, searched, sorted and
// filtered, with its bell reload; and the CSV of the whole posts list,
// streamed up to the export's row cap and queued above it. Each page is an
// Inertia visit with the asset version, as the panel's own pages make it.
// It grows the readers and the posts to each scale of BENCH_ROWS in turn,
// 10000 by default, and reports each case's median and 99th percentile
// latency, the queries it runs, and the size of its response, whole and
// gzipped:
//
//	BENCH_ROWS=10000,1000000 go test -tags bench ./bench -run '^$' -bench . -benchtime 50x
//
// A run on PostgreSQL, MySQL or MariaDB names a database whose name holds
// "bench", which the test client copies for each scale.
package bench

import (
	"bytes"
	"compress/gzip"
	"context"
	"fmt"
	"os"
	"slices"
	"strconv"
	"strings"
	"sync/atomic"
	"testing"
	"time"

	laravel "go.laravel.com"
	"go.laravel.com/db"
	"go.laravel.com/laraveltest"
	"go.laravel.com/model"
	"go.laravel.com/queuetest"
	"go.laravel.com/webtest"

	"halogenhq.dev/halogen"
	"halogenhq.dev/halogen/export"
	"halogenhq.dev/halogen/halogentest"

	"demo/models"
	"demo/tests"
)

// bulkKeys is how many readers one bulk delete selects: a page of the
// subscribers list, which selects the current page only.
const bulkKeys = 50

// firstNames and lastNames are the names the seeded readers take, as the
// community team's list holds them: Vietnamese and English, with and
// without accents.
var (
	firstNames = []string{"An", "Bảo", "Chi", "Dũng", "Hà", "Hải", "Linh", "Minh", "Ngọc", "Phương", "Quân", "Thảo", "Anna", "Ben", "Clara", "David"}
	lastNames  = []string{"Nguyễn", "Trần", "Lê", "Phạm", "Hoàng", "Huỳnh", "Phan", "Vũ", "Võ", "Đặng", "Bùi", "Đỗ", "Smith", "Jones", "Brown", "Wilson"}
	subjects   = []string{"Rust", "Go", "PostgreSQL", "Kubernetes", "WebAssembly", "TypeScript", "SQLite", "React"}
)

// splitMix64 is the seed's generator, so every run seeds the same rows.
type splitMix64 uint64

func (s *splitMix64) next() uint64 {
	*s += 0x9e3779b97f4a7c15
	z := uint64(*s)
	z = (z ^ (z >> 30)) * 0xbf58476d1ce4e5b9
	z = (z ^ (z >> 27)) * 0x94d049bb133111eb

	return z ^ (z >> 31)
}

// scales returns the numbers of readers and posts that the bench grows The
// Forge to, from BENCH_ROWS.
func scales(b *testing.B) []int {
	text := os.Getenv("BENCH_ROWS")
	if text == "" {
		return []int{10_000}
	}
	var found []int
	for part := range strings.SplitSeq(text, ",") {
		n, err := strconv.Atoi(strings.TrimSpace(part))
		if err != nil || n < 1 {
			b.Fatalf("BENCH_ROWS=%q isn't a list of numbers of rows", text)
		}
		found = append(found, n)
	}

	return found
}

// forge returns The Forge's test client on its seed with n more readers and
// n more posts, its publication, and the count of the queries that it runs.
func forge(b *testing.B, n int) (*laraveltest.Client, models.Publication, *atomic.Int64) {
	if url := os.Getenv("DATABASE_URL"); url != "" && !strings.HasPrefix(url, "sqlite") && !strings.Contains(url, "bench") {
		b.Skip("the bench writes millions of rows, so it runs on SQLite or on a database whose name holds \"bench\"")
	}
	queries := &atomic.Int64{}
	client := tests.New(b, laraveltest.OptionFunc(func(_ testing.TB, options *laravel.Options) {
		options.QueryListener = func(context.Context, db.ExecutedQuery) { queries.Add(1) }
	}))
	ctx := client.Context()
	forge, err := model.Query[models.Publication]().WhereEq("slug", "forge").First(ctx)
	if err != nil {
		b.Fatal(err)
	}
	writers, err := model.Query[models.User]().Pluck[int64](ctx, "id")
	if err != nil {
		b.Fatal(err)
	}
	sections, err := model.Query[models.Category]().Pluck[int64](ctx, "id")
	if err != nil {
		b.Fatal(err)
	}
	seed := splitMix64(n)
	const batch = 5_000
	readers := make([]models.Subscriber, 0, batch)
	posts := make([]models.Post, 0, batch)
	now := time.Now().UTC()
	for i := range n {
		first, last := firstNames[seed.next()%uint64(len(firstNames))], lastNames[seed.next()%uint64(len(lastNames))]
		readers = append(readers, models.Subscriber{
			PublicationID: forge.ID,
			Email:         fmt.Sprintf("reader%d@bench.example", i),
			FirstName:     first,
			LastName:      &last,
			Status:        []models.SubscriberStatus{models.SubscriberStatusPending, models.SubscriberStatusSubscribed, models.SubscriberStatusUnsubscribed}[seed.next()%3],
			Interests:     db.JSON[[]string]{V: []string{"weekly"}},
		})
		posts = append(posts, post(&seed, forge.ID, i, writers, sections, now))
		if len(readers) == batch || i == n-1 {
			if err := model.InsertMany(ctx, readers); err != nil {
				b.Fatal(err)
			}
			if err := model.InsertMany(ctx, posts); err != nil {
				b.Fatal(err)
			}
			readers, posts = readers[:0], posts[:0]
		}
	}
	// The planner reads the tables' statistics, as a database that holds
	// them for a while has them.
	for _, table := range []string{"subscribers", "posts"} {
		analyze := "analyze " + table
		if dialect := db.From(ctx).Dialect(); dialect == db.MySQL || dialect == db.MariaDB {
			analyze = "analyze table " + table
		}
		if _, err := db.From(ctx).Exec(ctx, analyze); err != nil {
			b.Fatal(err)
		}
	}

	return client, forge, queries
}

// post returns the bench's index-th post: an article by one of the staff,
// half of them published, most of them filed in a section, written up to
// three years before now.
func post(seed *splitMix64, publication int64, index int, writers, sections []int64, now time.Time) models.Post {
	hash := seed.next()
	subject := subjects[hash%uint64(len(subjects))]
	title := fmt.Sprintf("What %s taught the desk, part %d", subject, index/200+1)
	content := fmt.Sprintf("<p>%s.</p><h2>Where to start</h2><p>Begin with the smallest change that teaches you something about %s, measure it, and keep the notes.</p>", title, subject)
	excerpt := fmt.Sprintf("How the team behind The Forge works with %s, and what it learned on the way.", subject)
	reading := int32(4 + hash%15)
	created := now.Add(-time.Duration(hash>>16%(3*365*24*3600)) * time.Second)
	published := hash%2 == 0
	stage := []models.Stage{models.StagePitch, models.StageDraft, models.StageInReview}[hash>>4%3]
	var publishedAt *time.Time
	if published {
		stage = models.StageReady
		publishedAt = new(created.Add(24 * time.Hour))
	}
	var category *int64
	if hash>>28%9 != 0 {
		category = &sections[hash>>32%uint64(len(sections))]
	}

	return models.Post{
		PublicationID: publication,
		UserID:        writers[hash>>24%uint64(len(writers))],
		CategoryID:    category,
		Title:         title,
		Slug:          fmt.Sprintf("bench-%d", index),
		Excerpt:       &excerpt,
		Content:       &content,
		Stage:         stage,
		Published:     published,
		PublishedAt:   publishedAt,
		Visibility:    models.VisibilityPublic,
		ReadingTime:   &reading,
		CreatedAt:     created,
		UpdatedAt:     created,
	}
}

// measure runs visit, which returns a response, b.N times, and reports
// each visit's latency at its median and 99th percentile, its queries and
// its response's size, whole and gzipped.
func measure(b *testing.B, queries *atomic.Int64, visit func() *webtest.Response) {
	measureEach(b, queries, func(int) func() *webtest.Response { return visit })
}

// measureEach measures as measure does the visit that prepare returns for
// each sample, out of the time and the queries of what prepare does.
func measureEach(b *testing.B, queries *atomic.Int64, prepare func(sample int) func() *webtest.Response) {
	var took []time.Duration
	var ran int64
	var body string
	for b.Loop() {
		b.StopTimer()
		visit := prepare(len(took))
		b.StartTimer()
		before := queries.Load()
		start := time.Now()
		response := visit()
		took = append(took, time.Since(start))
		ran += queries.Load() - before
		body = response.Body
	}
	slices.Sort(took)
	percentile := func(p float64) float64 {
		return float64(took[min(len(took)-1, int(p*float64(len(took))))].Microseconds()) / 1000
	}
	var zipped bytes.Buffer
	writer := gzip.NewWriter(&zipped)
	if _, err := writer.Write([]byte(body)); err != nil {
		b.Fatal(err)
	}
	if err := writer.Close(); err != nil {
		b.Fatal(err)
	}
	b.ReportMetric(percentile(0.5), "p50-ms")
	b.ReportMetric(percentile(0.99), "p99-ms")
	b.ReportMetric(float64(ran)/float64(len(took)), "queries/op")
	b.ReportMetric(float64(len(body)), "resp-B")
	b.ReportMetric(float64(zipped.Len()), "resp-gzip-B")
}

func BenchmarkThePanel(b *testing.B) {
	for _, n := range scales(b) {
		b.Run(fmt.Sprintf("%d rows", n), func(b *testing.B) {
			client, publication, queries := forge(b, n)
			ctx := client.Context()
			actAs := halogentest.ActAsFirst[models.User](b, ctx, "role")
			moderator := actAs(client.Client.NewBrowser(), "moderator")
			admin := actAs(client.Client.NewBrowser(), "admin")

			for _, c := range []struct{ name, query string }{
				{"list", ""},
				{"search", "?search=pham"},
				{"sort by name", "?sort=first_name"},
			} {
				page := moderator.Get("/admin/forge/subscribers" + c.query).AssertOK()
				b.Run("subscribers: "+c.name, func(b *testing.B) {
					measure(b, queries, page.Reload)
				})
			}
			// A page of readers deleted at once, from rows added for each
			// sample and gone after it.
			b.Run("subscribers: bulk delete", func(b *testing.B) {
				list := moderator.From("/admin/forge/subscribers")
				measureEach(b, queries, func(sample int) func() *webtest.Response {
					leaving := make([]models.Subscriber, bulkKeys)
					for i := range leaving {
						leaving[i] = models.Subscriber{
							PublicationID: publication.ID,
							Email:         fmt.Sprintf("leaving.%d.%d@bench.example", sample, i),
							FirstName:     "Leaving",
							Interests:     db.JSON[[]string]{V: []string{}},
						}
					}
					if err := model.InsertMany(ctx, leaving); err != nil {
						b.Fatal(err)
					}
					keys, err := model.Query[models.Subscriber]().WhereEq("first_name", "Leaving").Pluck[int64](ctx, "id")
					if err != nil {
						b.Fatal(err)
					}
					routeKeys := make([]string, len(keys))
					for i, key := range keys {
						routeKeys[i] = strconv.FormatInt(key, 10)
					}

					return func() *webtest.Response {
						return halogentest.CallBulkAction(list, "/admin/forge/subscribers", "delete", routeKeys, nil).AssertRedirect("/admin/forge/subscribers")
					}
				})
				left, err := model.Query[models.Subscriber]().WhereEq("first_name", "Leaving").Count(ctx)
				if err != nil {
					b.Fatal(err)
				}
				if left > 0 {
					b.Errorf("%d selected subscribers were left", left)
				}
			})

			for _, c := range []struct{ name, query string }{
				{"list", ""},
				{"search", "?search=kubernetes"},
				{"sort by title", "?sort=title"},
				{"filter", "?filter[published]=true"},
			} {
				page := admin.Get("/admin/forge/posts" + c.query).AssertOK()
				b.Run("posts: "+c.name, func(b *testing.B) {
					measure(b, queries, page.Reload)
				})
			}
			page := admin.Get("/admin/forge/posts").AssertOK()
			b.Run("posts: bell reload", func(b *testing.B) {
				measure(b, queries, func() *webtest.Response { return page.ReloadOnly("unreadDatabaseNotificationsCount") })
			})

			// The CSV of the whole list: streamed up to the export's row
			// cap, and above it queued, when the sample runs the plan, the
			// batch's jobs and the job that finishes the file one after the
			// other, as a worker would. A user starts ten exports a minute,
			// so each sample starts a minute after the last, once the last
			// sample's file is gone from the files disk.
			posts, err := model.Query[models.Post]().Count(ctx)
			if err != nil {
				b.Fatal(err)
			}
			queued := posts > export.MaxRows
			name := "posts: export"
			var fake *queuetest.Fake
			if queued {
				name = "posts: queued export"
				fake = queuetest.New(client)
			}
			ranges := int((posts + halogen.ExportRangeRows - 1) / halogen.ExportRangeRows)
			choice := halogentest.ExportChoice{Columns: []string{"id", "title", "canonical_url"}}
			b.Run(name, func(b *testing.B) {
				list := admin.From("/admin/forge/posts")
				measureEach(b, queries, func(int) func() *webtest.Response {
					client.Travel(61 * time.Second)
					if err := client.Disk("local").DeleteDirectory(ctx, "halogen-files"); err != nil {
						b.Fatal(err)
					}

					return func() *webtest.Response {
						if !queued {
							return halogentest.Export(list, "/admin/forge/posts", choice).AssertOK()
						}
						response := halogentest.Export(list, "/admin/forge/posts", choice).AssertRedirect("/admin/forge/posts")
						client.Attempt(halogentest.QueuedExportPlan(b, fake, "posts")).AssertSucceeded()
						batches := fake.Batches()
						batch := batches[len(batches)-1]
						if batch.Name != "halogen.export.posts" || len(batch.Jobs) != ranges {
							b.Fatalf("the plan queued %s in %d ranges, not the posts in %d", batch.Name, len(batch.Jobs), ranges)
						}
						for _, job := range batch.Jobs {
							client.Attempt(job).AssertSucceeded()
						}
						halogentest.RunBatchThen(b, ctx, batch)
						client.Attempt(halogentest.QueuedExportFinish(b, fake, "posts")).AssertSucceeded()

						return response
					}
				})
			})
		})
	}
}
