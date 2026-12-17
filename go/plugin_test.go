package backup_test

import (
	"cmp"
	"context"
	"errors"
	"fmt"
	"net/http"
	"os"
	"path/filepath"
	"strconv"
	"strings"
	"testing"

	spatie "github.com/spatie/laravel-backup-go"
	laravel "go.laravel.com"
	"go.laravel.com/auth"
	"go.laravel.com/config"
	"go.laravel.com/db"
	"go.laravel.com/db/mysql"
	"go.laravel.com/db/postgres"
	"go.laravel.com/db/sqlite"
	"go.laravel.com/event"
	"go.laravel.com/laraveltest"
	"go.laravel.com/queue"
	"go.laravel.com/queuetest"
	"go.laravel.com/storage"

	"halogenhq.dev/halogen"
	"halogenhq.dev/halogen/halogentest"
	"halogenhq.dev/halogen/react"

	backup "github.com/halogenhq/halogen-backup/go"
)

// user is the tests' user. The first makes, deletes and downloads the backups,
// and the second sees them.
type user struct {
	ID   int64  `json:"id"`
	Name string `json:"name"`
}

func (u user) AuthIdentifier() string   { return strconv.FormatInt(u.ID, 10) }
func (user) AuthPassword() string       { return "" }
func (user) AuthRememberToken() string  { return "" }
func (u user) CanViewBackups() bool     { return u.ID <= 2 }
func (u user) CanManageBackups() bool   { return u.ID == 1 }
func (u user) CanDownloadBackups() bool { return u.ID == 1 }

var (
	ada = user{ID: 1, Name: "Ada"}
	bao = user{ID: 2, Name: "Bao"}
	eve = user{ID: 3, Name: "Eve"}
)

const (
	older = "2020-01-01-00-00-00.zip"
	newer = "2020-01-02-00-00-00.zip"
	large = 64 << 20
)

func everyone() auth.Ability[user] {
	return func(context.Context, *user) error { return nil }
}

func panel(plugin *backup.Plugin[user]) *halogen.Panel[user] {
	return halogen.NewPanel("admin", everyone).Renderer(react.New()).Plugins(plugin)
}

// newApp returns an application whose disk has two archives of the backup
// shop. The newer one is sparse, so it takes no room, and past what storage.Get
// reads into memory.
func newApp(t *testing.T) *laraveltest.Client {
	t.Helper()
	files := t.TempDir()
	if err := os.WriteFile(filepath.Join(files, "notes.txt"), []byte("notes"), 0o600); err != nil {
		t.Fatal(err)
	}
	plugin := backup.New[user](func(cfg *spatie.Config) {
		cfg.Name = "shop"
		cfg.Files.Include = []string{files}
		cfg.Databases = []string{}
		cfg.Disks = []string{"backups"}
		cfg.TemporaryDirectory = t.TempDir()
		cfg.Monitors = []spatie.Monitor{{Name: "shop", Disks: []string{"backups"}, Checks: []spatie.HealthCheck{spatie.MaximumAge(1)}}}
		cfg.Notifications.Channels = map[string][]string{}
	})
	client := laraveltest.New(t, laravel.Options{
		Drivers:  []db.Driver{sqlite.Driver, postgres.Driver, mysql.Driver},
		Packages: []laravel.Package{panel(plugin)},
		Configure: func(cfg *config.Config, _ *config.Env) {
			cfg.Filesystems.Disks["backups"] = config.LocalDisk{Root: t.TempDir()}
		},
	},
		laraveltest.Env(map[string]string{"DATABASE_URL": cmp.Or(os.Getenv("DATABASE_URL"), "sqlite::memory:")}),
	)
	for name, size := range map[string]int64{older: 1024, newer: large} {
		if err := storage.Use("backups").Put(client.Context(), "shop/"+name, []byte("archive")); err != nil {
			t.Fatal(err)
		}
		path, err := storage.Use("backups").Path(client.Context(), "shop/"+name)
		if err != nil {
			t.Fatal(err)
		}
		if err := os.Truncate(path, size); err != nil {
			t.Fatal(err)
		}
	}

	return client
}

func record(name string) string {
	var id strings.Builder
	for _, b := range []byte("backups:shop/" + name) {
		id.WriteString(strconv.FormatInt(int64(b)+0x100, 16)[1:])
	}

	return "/admin/backups/" + id.String()
}

// assertCard asserts that the first card of the widget W has the value, and the
// text in its description.
func assertCard[W any](t *testing.T, client *laraveltest.Client, value, text string) {
	t.Helper()
	page := client.ActingAs(&bao).Get("/admin/backups").AssertOK()
	cards := halogentest.StatsOverviewData[W](t, page).Stats
	if len(cards) == 0 {
		t.Fatal("the widget has no card")
	}
	if got := fmt.Sprint(cards[0].Value); !strings.Contains(got, value) {
		t.Errorf("the card has the value %s", got)
	}
	if cards[0].Description == nil || !strings.Contains(*cards[0].Description, text) {
		t.Errorf("the card doesn't say %q: %+v", text, cards[0])
	}
}

func TestThePluginConforms(t *testing.T) {
	schemas := os.DirFS(t.TempDir())
	halogentest.AssertPluginConforms(t, panel(backup.New[user]()), "backup", schemas)
	halogentest.AssertPluginConforms(t, panel(backup.New[user]().NavigationGroup("Administration").Queue("backups")), "backup", schemas)
	halogentest.AssertPluginConforms(t, panel(backup.New[user]().Cluster(halogen.NewCluster("Support"))), "backup", schemas)
}

func TestTheListHasTheArchivesAndTheCardSaysWhatIsWrong(t *testing.T) {
	client := newApp(t)
	client.ActingAs(&eve).Get("/admin/backups").AssertStatus(http.StatusForbidden)
	client.ActingAs(&bao).Get("/admin/backups").AssertOK().AssertSee(newer).AssertSee(older)
	assertCard[backup.DestinationCards[user]](t, client, "2 backups", "newest backup is too old")
}

func TestADownloadAsksForThePasswordAndForTheAbility(t *testing.T) {
	client := newApp(t)
	halogentest.CallAction(client.ActingAs(&bao).Client, record(newer), "download-backup", nil).AssertStatus(http.StatusForbidden)
	halogentest.CallAction(client.ActingAs(&ada).Client, record(newer), "download-backup", nil).AssertStatus(http.StatusLocked)

	confirmed := halogentest.WithPasswordConfirmed(client.ActingAs(&ada), &ada)
	link := halogentest.CallAction(confirmed.WithHeader("X-Inertia", "true").Client, record(newer), "download-backup", nil).Header.Get("X-Inertia-Location")
	if link == "" {
		t.Fatal("the run has no link to the file")
	}
	if got := len(confirmed.Get(link).AssertOK().Body); got != large {
		t.Errorf("the download has %d bytes", got)
	}
	halogentest.CallAction(confirmed.Client, "/admin/backups/6574632f706173737764", "download-backup", nil).AssertStatus(http.StatusNotFound)
}

func TestTheLastBackupOfADestinationStays(t *testing.T) {
	client := newApp(t)
	halogentest.CallAction(client.ActingAs(&ada).Client, record(newer), "delete", nil).AssertStatus(http.StatusForbidden)
	halogentest.CallAction(client.ActingAs(&bao).Client, record(older), "delete", nil).AssertStatus(http.StatusForbidden)
	halogentest.CallAction(client.ActingAs(&ada).Client, record(older), "delete", nil)
	for name, want := range map[string]bool{older: false, newer: true} {
		if exists, err := storage.Use("backups").Exists(client.Context(), "shop/"+name); err != nil || exists != want {
			t.Errorf("%s is there: %t, %v", name, exists, err)
		}
		key := strings.TrimPrefix(record(name), "/admin/backups/")
		if exists, err := (backup.Backups[user]{}).Exists(client.Context(), key); err != nil || exists != want {
			t.Errorf("the store holds %s: %t, %v", name, exists, err)
		}
	}
}

func TestABackupIsFollowedToItsEnd(t *testing.T) {
	client := newApp(t)
	halogentest.CallResourceAction(client.ActingAs(&bao).Client, "/admin/backups", "back-up-now", nil).AssertStatus(http.StatusForbidden)
	if err := queue.DispatchSync(client.Context(), backup.MakeBackup{By: "Ada"}); err != nil {
		t.Fatal(err)
	}
	assertCard[backup.LastRun[user]](t, client, "Finished", "By Ada")
	assertCard[backup.DestinationCards[user]](t, client, "3 backups", "")
}

func TestABackupIsQueuedOnce(t *testing.T) {
	client := newApp(t)
	fake := queuetest.New(client)
	for range 2 {
		halogentest.CallResourceAction(client.ActingAs(&ada).Client, "/admin/backups", "back-up-now", nil)
	}
	fake.AssertPushedTimes[backup.MakeBackup](1)
	assertCard[backup.LastRun[user]](t, client, "Waiting for a worker", "By Ada")
}

func TestAScheduledRunThatFailsShowsWhy(t *testing.T) {
	client := newApp(t)
	failure := spatie.BackupHasFailed{Err: errors.New("pg_dump isn't installed"), BackupName: "shop"}
	if err := event.Dispatch(client.Context(), failure); err != nil {
		t.Fatal(err)
	}
	assertCard[backup.LastRun[user]](t, client, "Failed", "pg_dump isn't installed")
}
