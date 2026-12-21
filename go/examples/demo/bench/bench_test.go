//go:build bench

// Package bench measures The Forge in Go with the cases of the Rust Forge's
// bench (rust/examples/demo/benches/panel), under the same names and on the
// same rows, so that the two reports read side by side. Each page is
// an Inertia visit with the asset version, as the panel's own pages make it:
//
//	DATABASE_URL=postgres://127.0.0.1/halogen_bench BENCH_ROWS=10000,1000000 \
//		go test -tags bench ./bench -run '^$' -bench . -benchtime 10s -timeout 0
//
// The bench empties the database that DATABASE_URL names, whose name must hold
// "bench", and grows the subscribers, the posts and the comments to each scale
// of BENCH_ROWS in turn, 10000 by default. BENCH_REUSE=1 keeps the database that
// an earlier run left. The tables go to stdout, and to the job's summary on
// GitHub Actions. BENCH_OUT names the JSON report, and BENCH_BASELINE an earlier
// one, against which the summary lists where a case's queries, policy calls,
// payload or median grew. The run fails only when a case's request fails.
package bench

import (
	"bytes"
	"cmp"
	"compress/gzip"
	"context"
	"encoding/json/v2"
	"fmt"
	"log/slog"
	"maps"
	"math"
	"net/http"
	"os"
	"path"
	"path/filepath"
	"runtime"
	"slices"
	"strconv"
	"strings"
	"sync/atomic"
	"syscall"
	"testing"
	"time"

	"go.laravel.com/db"
	"go.laravel.com/laraveltest"
	"go.laravel.com/model"
	"go.laravel.com/queuetest"
	"go.laravel.com/webtest"

	"halogenhq.dev/halogen"
	"halogenhq.dev/halogen/export"
	"halogenhq.dev/halogen/halogentest"
	"halogenhq.dev/halogen/halogentest/conformance"

	"demo/bootstrap"
	"demo/models"
	"demo/tests"
)

const (
	// The tests' key, with which BENCH_REUSE=1 reads what an earlier run wrote.
	key = "base64:dGhlLWZvcmdlLWNvbmZvcm1hbmNlLWNhc2VzLWtleSE="

	subscribersURL = "/admin/forge/subscribers"
	postsURL       = "/admin/forge/posts"

	// A page of the subscribers list, which a bulk delete selects.
	pageOfReaders = 50
)

func BenchmarkThePanel(b *testing.B) {
	run := &report{Language: "go"}
	isFresh := os.Getenv("BENCH_REUSE") != "1"
	for _, rows := range scales(b) {
		b.Run(fmt.Sprintf("%d rows", rows), func(b *testing.B) {
			s := open(b, rows, isFresh)
			isFresh = false
			run.Engine = s.conn.Dialect().String()
			run.Server = server(b, s.ctx, s.conn)
			run.Scales = append(run.Scales, s.scale)

			s.subscribers()
			s.posts()
			s.export()
			// The moderator's default view redirects the list to its tab, which the browser follows.
			s.visit("comments: list", s.moderator, "/admin/forge/comments")
			s.visit("dashboard", s.admin, "/admin/forge")
		})
	}
	run.publish(b)
}

// From BENCH_ROWS.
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

// A suite is the cases at one scale. Each scale has an application of its own,
// since a queue's fake stays in the application that it's installed in.
type suite struct {
	b                *testing.B
	client           *laraveltest.Client
	ctx              context.Context
	conn             *db.DB
	queries          *queryLog
	policyCalls      *atomic.Int64
	publication      int64
	version          string
	admin, moderator *webtest.Client
	scale            *scale
	// Why the case that runs failed.
	why string
}

func open(b *testing.B, rows int, isFresh bool) *suite {
	url, _, _ := strings.Cut(os.Getenv("DATABASE_URL"), "?")
	if !strings.Contains(path.Base(url), "bench") {
		b.Fatal(`the bench empties its database, so DATABASE_URL names one whose name holds "bench"`)
	}
	_, file, _, _ := runtime.Caller(0)
	queries := &queryLog{}
	options := tests.WithoutImageMagick(bootstrap.Options())
	options.Logger = slog.New(slog.NewTextHandler(os.Stderr, &slog.HandlerOptions{Level: slog.LevelError}))
	options.QueryListener = queries.listen
	policyCalls := &atomic.Int64{}
	for _, pkg := range options.Packages {
		if panel, ok := pkg.(*halogen.Panel[models.User]); ok && panel.ID() == "admin" {
			// It runs before each policy check of the panel, and leaves the answer to the policy.
			panel.AuthorizeFunc(func(context.Context, *models.User, halogen.PolicyAbility) (*bool, error) {
				policyCalls.Add(1)
				return nil, nil
			})
		}
	}
	client := laraveltest.New(b, options, laraveltest.FakeDisk("local", "public"), laraveltest.Env(map[string]string{
		"APP_BASE_PATH": filepath.Dir(filepath.Dir(file)),
		"APP_NAME":      "The Forge",
		"APP_ENV":       "production",
		"APP_DEBUG":     "false",
		// The host of httptest's requests, since production answers APP_URL's alone.
		"APP_URL":          "http://example.com",
		"APP_KEY":          key,
		"PERMISSION_TEAMS": "true",
	}))
	if isFresh {
		client.Command("migrate:fresh --seed --force").AssertSuccessful()
	}

	ctx := client.Context()
	forge, err := model.Query[models.Publication]().WhereEq("slug", "forge").First(ctx)
	if err != nil {
		b.Fatal(err)
	}
	started := time.Now()
	if err := grow(ctx, forge.ID, rows); err != nil {
		b.Fatal(err)
	}
	seeded := time.Since(started)

	actAs := conformance.ActAsFirst[models.User](b, ctx, "role")
	admin := actAs(client.Client.NewBrowser(), "admin")
	var dashboard inertiaPage
	if err := json.Unmarshal([]byte(admin.Get("/admin/forge").Reload().Body), &dashboard); err != nil {
		b.Fatal(err)
	}

	return &suite{
		b:           b,
		client:      client,
		ctx:         ctx,
		conn:        db.From(ctx),
		queries:     queries,
		policyCalls: policyCalls,
		publication: forge.ID,
		version:     dashboard.Version,
		admin:       admin,
		moderator:   actAs(client.Client.NewBrowser(), "moderator"),
		scale:       &scale{Rows: rows, SeedSeconds: seeded.Seconds(), Cases: []*benchCase{}, Failed: []failed{}},
	}
}

type inertiaPage struct {
	Version       string              `json:"version"`
	DeferredProps map[string][]string `json:"deferredProps"`
	OnceProps     map[string]any      `json:"onceProps"`
}

// The list loads its records after its page, so each visit is the partial
// reload that the browser makes for them once the page is in, which runs the
// list's queries.
func (s *suite) subscribers() {
	list := fmt.Sprintf("%s?per_page=%d", subscribersURL, pageOfReaders)
	var page inertiaPage
	if err := json.Unmarshal([]byte(s.inertia(s.moderator).Get(list).Body), &page); err != nil {
		s.b.Fatal(err)
	}
	var records []string
	for _, props := range page.DeferredProps {
		if slices.Contains(props, "records") {
			records = props
		}
	}
	if records == nil {
		s.b.Fatal("the subscribers list loads its records with its page")
	}
	reload := s.moderator.
		WithHeader("X-Inertia-Partial-Component", "Halogen/Resources/Index").
		WithHeader("X-Inertia-Partial-Data", strings.Join(records, ","))
	readers := count(s.b, s.ctx, model.Query[models.Subscriber]().WhereEq("publication_id", s.publication))

	s.visit("subscribers: list", reload, list)
	s.visit("subscribers: search", reload, list+"&search=pham")
	s.visit("subscribers: sort by name", reload, list+"&sort=first_name")
	s.visit("subscribers: filter", reload, list+"&filter[status]=pending&filter[confirmed_at]=false")
	// A page deep in the list, turned from the one before it, which carries the total that the list counted.
	s.visit("subscribers: deep page", reload, fmt.Sprintf("%s&page=%d&total=%d", list, max(readers/pageOfReaders/2, 1), readers))

	from := s.moderator.From(subscribersURL).WithoutRedirects()
	// A reader the team adds from a meetup's sign-up sheet, who confirmed there.
	s.run("subscribers: store", func(b *testing.B) {
		last, sent := s.lastReader(b), 0
		s.measure(b, "subscribers: store", func(n int) attempt {
			sent++
			reader := map[string]any{
				"email":      fmt.Sprintf("added.%d.%d@bench.example.org", n, last),
				"first_name": "Mai",
				"status":     models.SubscriberStatusSubscribed,
				"interests":  []string{"events"},
			}
			return attempt{send: func() *webtest.Response { return s.done(b, from.PostJSON(subscribersURL, reader)) }}
		})
		if added := s.deleteReadersAfter(b, last); added != int64(sent) {
			s.fatalf(b, "%d subscribers were added by %d requests", added, sent)
		}
	})
	// A page of readers deleted at once, from rows added for each request and gone after it.
	s.run("subscribers: bulk delete", func(b *testing.B) {
		last := s.lastReader(b)
		s.measure(b, "subscribers: bulk delete", func(n int) attempt {
			first := s.lastReader(b)
			leaving := make([]models.Subscriber, pageOfReaders)
			for i := range leaving {
				leaving[i] = models.Subscriber{
					PublicationID: s.publication,
					Email:         fmt.Sprintf("leaving.%d.%d.%d@bench.example.org", n, i, first),
					FirstName:     "Leaving",
					Interests:     db.JSON[[]string]{V: []string{}},
				}
			}
			if err := model.InsertMany(s.ctx, leaving); err != nil {
				s.fatalf(b, "%v", err)
			}
			ids, err := model.Query[models.Subscriber]().Where("id", ">", first).Pluck[int64](s.ctx, "id")
			if err != nil {
				s.fatalf(b, "%v", err)
			}
			keys := make([]any, len(ids))
			for i, id := range ids {
				keys[i] = id
			}
			return attempt{send: func() *webtest.Response {
				return s.done(b, halogentest.CallBulkAction(from, subscribersURL, "delete", keys, nil))
			}}
		})
		if left := s.deleteReadersAfter(b, last); left > 0 {
			s.fatalf(b, "%d selected subscribers were left", left)
		}
	})
}

func (s *suite) lastReader(b *testing.B) int64 {
	last, err := model.Query[models.Subscriber]().Max[int64](s.ctx, "id")
	if err != nil {
		s.fatalf(b, "%v", err)
	}

	return last
}

func (s *suite) deleteReadersAfter(b *testing.B, last int64) int64 {
	deleted, err := model.Query[models.Subscriber]().Where("id", ">", last).Delete(s.ctx)
	if err != nil {
		s.fatalf(b, "%v", err)
	}

	return deleted
}

func (s *suite) posts() {
	short := s.visit("posts: list", s.admin, postsURL)
	// A page of 40 rows more, whose allocations above the first page's are those rows'.
	if long := s.visit("posts: list of 50", s.admin, postsURL+"?per_page=50"); short != nil && long != nil {
		long.AllocationsPerRow = (max(long.Allocations, short.Allocations) - short.Allocations) / 40
	}
	// A visit back to the list, whose schema and sidebar the browser keeps from the one before.
	var before inertiaPage
	if err := json.Unmarshal([]byte(s.inertia(s.admin).Get(postsURL).Body), &before); err != nil {
		s.b.Fatal(err)
	}
	kept := strings.Join(slices.Sorted(maps.Keys(before.OnceProps)), ",")
	s.visit("posts: list again", s.admin.WithHeader("X-Inertia-Except-Once-Props", kept), postsURL)
	// The fees of every post, which the list asks for after its page.
	s.visit("posts: summaries", s.admin.
		WithHeader("X-Inertia-Partial-Component", "Halogen/Resources/Index").
		WithHeader("X-Inertia-Partial-Data", "allSummaries"), postsURL)
	s.visit("posts: search", s.admin, postsURL+"?search=kubernetes")
	s.visit("posts: search an author", s.admin, postsURL+"?search=linh+tran")
	// A reader's dish, searched as an editor types it, without its accents, which the full-text index folds. No seeded
	// post names it.
	s.run("posts: search for pho", func(b *testing.B) {
		const title = "Phở Hà Nội, from the stall to the stack"
		writer, err := model.Query[models.User]().OrderBy("id").Value[int64](s.ctx, "id")
		if err != nil {
			s.fatalf(b, "%v", err)
		}
		pho := models.Post{PublicationID: s.publication, UserID: writer, Title: title, Excerpt: new(title), Content: new("<p>" + title + ".</p>")}
		if err := model.Create(s.ctx, &pho); err != nil {
			s.fatalf(b, "%v", err)
		}
		found := s.page(b, "posts: search for pho", s.admin, postsURL+"?search=pho")
		if _, err := model.Query[models.Post]().WhereEq("id", pho.ID).Delete(s.ctx); err != nil {
			s.fatalf(b, "%v", err)
		}
		if !strings.Contains(found.body, "from the stall to the stack") {
			s.fatalf(b, "didn't find %q", title)
		}
	})

	total := count(s.b, s.ctx, model.Query[models.Post]().WhereEq("publication_id", s.publication))
	// The oldest posts, on the list's last page, which the list reads from its end.
	s.visit("posts: last page", s.admin, fmt.Sprintf("%s?page=%d&total=%d", postsURL, (total+9)/10, total))
	s.visit("posts: sort by title", s.admin, postsURL+"?sort=title")
	s.visit("posts: sort by author", s.admin, postsURL+"?sort=user__name")
	s.visit("posts: filter", s.admin, postsURL+"?filter[published]=true")
	s.visit("posts: bell reload", s.admin.
		WithHeader("X-Inertia-Partial-Component", "Halogen/Resources/Index").
		WithHeader("X-Inertia-Partial-Data", "unreadDatabaseNotificationsCount"), postsURL)
	last, err := model.Query[models.Post]().Max[int64](s.ctx, "id")
	if err != nil {
		s.b.Fatal(err)
	}
	s.visit("posts: edit", s.admin, fmt.Sprintf("%s/%d/edit", postsURL, last))
}

// The CSV of the whole list: streamed up to the export's row cap, and above it
// queued, when the sample runs the plan, the batch's jobs and the job that
// finishes the file one after the other, as a worker would. A user starts ten
// exports a minute, so each sample starts a minute after the last, once the
// last sample's file is gone from the files disk.
func (s *suite) export() {
	total := count(s.b, s.ctx, model.Query[models.Post]().WhereEq("publication_id", s.publication))
	isQueued := total > export.MaxRows
	name := "posts: export"
	if isQueued {
		name = "posts: queued export"
	}
	s.run(name, func(b *testing.B) {
		var fake *queuetest.Fake
		if isQueued {
			fake = queuetest.New(s.client)
		}
		list := s.admin.From(postsURL)
		exported := s.measure(b, name, func(int) attempt {
			s.client.Travel(61 * time.Second)
			if err := s.client.Disk("local").DeleteDirectory(s.ctx, "halogen-files"); err != nil {
				s.fatalf(b, "%v", err)
			}
			next := attempt{send: func() *webtest.Response {
				return s.done(b, halogentest.Export(list, postsURL, halogentest.ExportChoice{}))
			}}
			if isQueued {
				next.then = func() { s.runExport(b, fake, (total+halogen.ExportRangeRows-1)/halogen.ExportRangeRows) }
			}

			return next
		})
		exported.Rows = total
	})
}

func (s *suite) runExport(b *testing.B, fake *queuetest.Fake, ranges int) {
	queuetest.Attempt(b, s.ctx, halogentest.QueuedExportPlan(b, fake, "posts")).AssertSucceeded()
	batches := fake.Batches()
	if len(batches) == 0 {
		s.fatalf(b, "the export's plan queued no batch")
	}
	batch := batches[len(batches)-1]
	if batch.Name != "halogen.export.posts" || len(batch.Jobs) != ranges {
		s.fatalf(b, "the plan queued %s in %d ranges, not the posts in %d", batch.Name, len(batch.Jobs), ranges)
	}
	for _, job := range batch.Jobs {
		queuetest.Attempt(b, s.ctx, job).AssertSucceeded()
	}
	halogentest.RunBatchThen(b, s.ctx, batch)
	queuetest.Attempt(b, s.ctx, halogentest.QueuedExportFinish(b, fake, "posts")).AssertSucceeded()
}

func count[T any](b *testing.B, ctx context.Context, query *model.Builder[T]) int {
	total, err := query.Count(ctx)
	if err != nil {
		b.Fatal(err)
	}

	return total
}

// An attempt is the request of a sample, and what finishes its work after its
// response, within the sample's time.
type attempt struct {
	send func() *webtest.Response
	then func()
}

func (s *suite) run(name string, measure func(b *testing.B)) {
	s.why = "failed as the run's output says"
	if !s.b.Run(name, measure) {
		s.scale.Failed = append(s.scale.Failed, failed{Name: name, Error: s.why})
	}
}

func (s *suite) fatalf(b *testing.B, format string, arguments ...any) {
	b.Helper()
	s.why = fmt.Sprintf(format, arguments...)
	b.Fatal(s.why)
}

// visit returns nil for a case that -bench leaves out or that failed.
func (s *suite) visit(name string, browser *webtest.Client, url string) *benchCase {
	var measured *benchCase
	s.run(name, func(b *testing.B) { measured = s.page(b, name, browser, url) })

	return measured
}

func (s *suite) page(b *testing.B, name string, browser *webtest.Client, url string) *benchCase {
	browser = s.inertia(browser)

	return s.measure(b, name, func(int) attempt {
		return attempt{send: func() *webtest.Response {
			response := browser.Get(url)
			if response.Status != http.StatusOK || response.Header.Get("X-Inertia") != "true" {
				s.refused(b, response)
			}

			return response
		}}
	})
}

func (s *suite) inertia(browser *webtest.Client) *webtest.Client {
	return browser.WithHeader("X-Inertia", "true").WithHeader("X-Inertia-Version", s.version)
}

// The redirect or the file of a write.
func (s *suite) done(b *testing.B, response *webtest.Response) *webtest.Response {
	if response.Status < http.StatusOK || response.Status >= http.StatusBadRequest {
		s.refused(b, response)
	}

	return response
}

func (s *suite) refused(b *testing.B, response *webtest.Response) {
	b.Helper()
	why := response.Header.Get("Location")
	if response.Cause != nil {
		why = response.Cause.Error()
	}
	s.fatalf(b, "answered %d %s", response.Status, why)
}

// measure samples a case until the time of -benchtime is up. What prepare does
// stays out of its numbers.
func (s *suite) measure(b *testing.B, name string, prepare func(n int) attempt) *benchCase {
	// The first request warms the pools and the caches as a running server has them, and its queries are explained.
	first := prepare(0)
	statements := s.queries.capture(func() { first.send() })
	if first.then != nil {
		first.then()
	}

	var took, cpu []time.Duration
	var queries, policyCalls []int64
	var allocations, allocated []uint64
	var body string
	var before, after runtime.MemStats
	for b.Loop() {
		b.StopTimer()
		next := prepare(len(took) + 1)
		ran, asked := s.queries.ran.Load(), s.policyCalls.Load()
		runtime.ReadMemStats(&before)
		b.StartTimer()
		used := s.cpuTime(b)
		started := time.Now()
		response := next.send()
		if next.then != nil {
			next.then()
		}
		elapsed := time.Since(started)
		used = s.cpuTime(b) - used
		b.StopTimer()
		runtime.ReadMemStats(&after)
		took = append(took, elapsed)
		cpu = append(cpu, used)
		queries = append(queries, s.queries.ran.Load()-ran)
		policyCalls = append(policyCalls, s.policyCalls.Load()-asked)
		allocations = append(allocations, after.Mallocs-before.Mallocs)
		allocated = append(allocated, after.TotalAlloc-before.TotalAlloc)
		body = response.Body
		b.StartTimer()
	}

	measured := &benchCase{
		Name:        name,
		Samples:     len(took),
		P50:         milliseconds(percentile(took, 50)),
		P99:         milliseconds(percentile(took, 99)),
		CPU:         milliseconds(percentile(cpu, 50)),
		Queries:     percentile(queries, 50),
		PolicyCalls: new(percentile(policyCalls, 50)),
		Bytes:       len(body),
		GzipBytes:   gzipped(b, body),
		Allocations: percentile(allocations, 50),
		AllocatedKB: percentile(allocated, 50) / 1024,
		Plans:       explain(s.ctx, s.conn, statements),
		body:        body,
	}
	s.scale.Cases = append(s.scale.Cases, measured)
	if plan := checkPlans(s.conn.Dialect(), name, measured.Plans); plan != "" {
		b.Logf("%s reads without its index: %s", name, plan)
		s.scale.Unindexed = append(s.scale.Unindexed, unindexed{Name: name, Plan: plan})
	}

	return measured
}

// cpuTime is the process's, in every thread, the garbage collector's among them.
func (s *suite) cpuTime(b *testing.B) time.Duration {
	var used syscall.Rusage
	if err := syscall.Getrusage(syscall.RUSAGE_SELF, &used); err != nil {
		s.fatalf(b, "%v", err)
	}

	return time.Duration(used.Utime.Nano() + used.Stime.Nano())
}

// By nearest rank.
func percentile[T cmp.Ordered](values []T, percent int) T {
	sorted := slices.Sorted(slices.Values(values))

	return sorted[max((len(sorted)*percent+99)/100, 1)-1]
}

func milliseconds(elapsed time.Duration) float64 {
	return math.Round(elapsed.Seconds()*10_000) / 10
}

func gzipped(b *testing.B, body string) int {
	var zipped bytes.Buffer
	writer := gzip.NewWriter(&zipped)
	if _, err := writer.Write([]byte(body)); err != nil {
		b.Fatal(err)
	}
	if err := writer.Close(); err != nil {
		b.Fatal(err)
	}

	return zipped.Len()
}
