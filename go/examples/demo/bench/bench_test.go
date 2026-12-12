// Package bench measures The Forge in Go at the Rust bench's scales: the
// subscribers list that the community team works in, at its defaults,
// searched and sorted, and the posts list's bell reload, each an Inertia
// visit with the asset version, as the panel's own pages make it. Each runs
// over BENCH_ROWS readers of The Forge, 10000 by default, and reports the
// median and the 99th percentile of its latency, the queries it runs, and
// the size of its response, whole and gzipped:
//
//	BENCH_ROWS=1000000 go test ./bench -run '^$' -bench . -benchtime 50x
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
	"go.laravel.com/webtest"

	"halogenhq.dev/halogen/halogentest"

	"demo/models"
	"demo/tests"
)

// firstNames and lastNames are the names the seeded readers take, as the
// community team's list holds them: Vietnamese and English, with and
// without accents.
var (
	firstNames = []string{"An", "Bảo", "Chi", "Dũng", "Hà", "Hải", "Linh", "Minh", "Ngọc", "Phương", "Quân", "Thảo", "Anna", "Ben", "Clara", "David"}
	lastNames  = []string{"Nguyễn", "Trần", "Lê", "Phạm", "Hoàng", "Huỳnh", "Phan", "Vũ", "Võ", "Đặng", "Bùi", "Đỗ", "Smith", "Jones", "Brown", "Wilson"}
)

// splitMix64 is the seed's generator, so every run seeds the same readers.
type splitMix64 uint64

func (s *splitMix64) next() uint64 {
	*s += 0x9e3779b97f4a7c15
	z := uint64(*s)
	z = (z ^ (z >> 30)) * 0xbf58476d1ce4e5b9
	z = (z ^ (z >> 27)) * 0x94d049bb133111eb

	return z ^ (z >> 31)
}

// rows returns how many readers the bench seeds, from BENCH_ROWS.
func rows(b *testing.B) int {
	text := os.Getenv("BENCH_ROWS")
	if text == "" {
		return 10_000
	}
	n, err := strconv.Atoi(text)
	if err != nil || n < 1 {
		b.Fatalf("BENCH_ROWS=%q isn't a number of readers", text)
	}

	return n
}

// forge returns The Forge's test client on its seed with n more readers,
// and the count of the queries that it runs.
func forge(b *testing.B, n int) (*laraveltest.Client, *atomic.Int64) {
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
	seed := splitMix64(n)
	const batch = 5_000
	readers := make([]models.Subscriber, 0, batch)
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
		if len(readers) == batch || i == n-1 {
			if err := model.InsertMany(ctx, readers); err != nil {
				b.Fatal(err)
			}
			readers = readers[:0]
		}
	}
	// The planner reads the readers' statistics, as a database that holds
	// them for a while has them.
	analyze := "analyze subscribers"
	if dialect := db.From(ctx).Dialect(); dialect == db.MySQL || dialect == db.MariaDB {
		analyze = "analyze table subscribers"
	}
	if _, err := db.From(ctx).Exec(ctx, analyze); err != nil {
		b.Fatal(err)
	}

	return client, queries
}

// measure runs visit, which returns a response, b.N times, and reports
// each visit's latency at its median and 99th percentile, its queries and
// its response's size, whole and gzipped.
func measure(b *testing.B, queries *atomic.Int64, visit func() *webtest.Response) {
	var took []time.Duration
	var body string
	queries.Store(0)
	for b.Loop() {
		start := time.Now()
		response := visit()
		took = append(took, time.Since(start))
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
	b.ReportMetric(float64(queries.Load())/float64(len(took)), "queries/op")
	b.ReportMetric(float64(len(body)), "resp-B")
	b.ReportMetric(float64(zipped.Len()), "resp-gzip-B")
}

func BenchmarkTheSubscribersList(b *testing.B) {
	client, queries := forge(b, rows(b))
	moderator := halogentest.ActAsFirst[models.User](b, client.Context(), "role")(client.Client.NewBrowser(), "moderator")
	for _, c := range []struct{ name, query string }{
		{"list", ""},
		{"search", "?search=pham"},
		{"sort by name", "?sort=first_name"},
	} {
		page := moderator.Get("/admin/forge/subscribers" + c.query).AssertOK()
		b.Run(c.name, func(b *testing.B) {
			measure(b, queries, page.Reload)
		})
	}
}

func BenchmarkThePostsBellReload(b *testing.B) {
	client, queries := forge(b, rows(b))
	editor := halogentest.ActAsFirst[models.User](b, client.Context(), "role")(client.Client.NewBrowser(), "editor")
	page := editor.Get("/admin/forge/posts").AssertOK()
	measure(b, queries, func() *webtest.Response { return page.ReloadOnly("unreadDatabaseNotificationsCount") })
}
