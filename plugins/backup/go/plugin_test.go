package backup_test

import (
	"cmp"
	"context"
	"crypto/hmac"
	"crypto/sha256"
	"encoding/hex"
	"encoding/json/v2"
	"errors"
	"fmt"
	"net/http"
	"os"
	"path/filepath"
	"slices"
	"strconv"
	"strings"
	"testing"
	"time"

	spatie "github.com/spatie/laravel-backup-go"
	laravel "go.laravel.com"
	"go.laravel.com/auth"
	"go.laravel.com/cache"
	"go.laravel.com/config"
	"go.laravel.com/db"
	"go.laravel.com/db/mysql"
	"go.laravel.com/db/postgres"
	"go.laravel.com/db/sqlite"
	"go.laravel.com/event"
	"go.laravel.com/lang"
	"go.laravel.com/laraveltest"
	"go.laravel.com/notificationtest"
	"go.laravel.com/queue"
	"go.laravel.com/queuetest"
	"go.laravel.com/schema"
	"go.laravel.com/storage"
	"go.laravel.com/webtest"

	"halogenhq.dev/halogen"
	"halogenhq.dev/halogen/halogentest"
	"halogenhq.dev/halogen/react"
	halogenschema "halogenhq.dev/halogen/schema"

	backup "github.com/halogenhq/halogen-backup/go"
)

// user is the tests' user, in the users table, by whose ID a queued run reads
// them again. The first makes the backups, deletes and downloads the
// archives, the second sees them, and the third doesn't.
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
	// Past what storage.Get reads into memory.
	large = 4 * storage.MaxGet

	appKey = "base64:aGFsb2dlbi1iYWNrdXAtdGVzdC1rZXktMzItYnl0ZXM="
)

func everyone() auth.Ability[user] {
	return func(context.Context, *user) error { return nil }
}

// A run tells who pressed "Back up now" how it went in a database
// notification, here the test kit's.
func panel(plugin *backup.Plugin[user]) *halogen.Panel[user] {
	return halogen.NewPanel("admin", everyone).
		Renderer(react.New()).
		DatabaseNotifications(halogentest.FixtureNotifications()).
		Plugins(plugin)
}

func createUsersTable(ctx context.Context) error {
	return schema.Create(ctx, "users", func(table *schema.Blueprint) {
		table.ID()
		table.String("name")
	})
}

// newApp returns an application whose disk has two archives of the backup
// shop, sparse so they take no room, and whose second monitored disk is a
// file, which can't be listed, with the settings that configure changes.
func newApp(t *testing.T, configure ...func(*spatie.Config)) *laraveltest.Client {
	t.Helper()

	return newAppOf(t, func(*backup.Plugin[user]) {}, configure...)
}

func newAppOf(t *testing.T, set func(*backup.Plugin[user]), configure ...func(*spatie.Config)) *laraveltest.Client {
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
		cfg.Monitors = []spatie.Monitor{{
			Name:   "shop",
			Disks:  []string{"backups", "broken"},
			Checks: []spatie.HealthCheck{spatie.MaximumAge(24 * time.Hour)},
		}}
		cfg.Notifications.Channels = map[string][]string{}
		for _, change := range configure {
			change(cfg)
		}
	})
	set(plugin)
	client := laraveltest.New(t, laravel.Options{
		Drivers: []db.Driver{sqlite.Driver, postgres.Driver, mysql.Driver},
		Migrations: append([]db.Migration{
			{Name: "0001_01_01_000000_create_users_table", Run: createUsersTable},
			{Name: "0001_01_01_000002_create_jobs_table", Run: queue.CreateTables},
		}, halogentest.FixtureMigrations...),
		Packages: []laravel.Package{panel(plugin)},
		Configure: func(cfg *config.Config, _ *config.Env) {
			cfg.Filesystems.Disks["backups"] = config.LocalDisk{Root: t.TempDir()}
			cfg.Filesystems.Disks["broken"] = config.LocalDisk{Root: filepath.Join(files, "notes.txt")}
		},
	},
		laraveltest.Env(map[string]string{"APP_KEY": appKey, "DATABASE_URL": cmp.Or(os.Getenv("DATABASE_URL"), "sqlite::memory:")}),
		laraveltest.RefreshDatabase,
	)
	for _, member := range []user{ada, bao, eve} {
		if err := db.Table("users").Insert(client.Context(), db.Values{"id": member.ID, "name": member.Name}); err != nil {
			t.Fatal(err)
		}
	}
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

// key returns the ID of the archive name of the disk backups.
func key(name string) string { return keyOn("backups", name) }

func keyOn(disk, name string) string {
	mac := hmac.New(sha256.New, []byte(appKey))
	mac.Write([]byte(disk + ":shop/" + name))

	return hex.EncodeToString(mac.Sum(nil))
}

func record(name string) string { return "/admin/backups/" + key(name) }

// cards returns the cards of the widget W, as Bao sees them.
func cards[W any](t *testing.T, client *laraveltest.Client) []halogenschema.Stat {
	t.Helper()
	page := client.ActingAs(&bao).Get("/admin/backups").AssertOK()
	stats := halogentest.StatsOverviewData[W](t, page).Stats
	if len(stats) == 0 {
		t.Fatal("the widget has no card")
	}

	return stats
}

// assertCard asserts that card has the value, and each of texts in its
// description.
func assertCard(t *testing.T, card halogenschema.Stat, value string, texts ...string) {
	t.Helper()
	var shown any
	if err := json.Unmarshal(card.Value, &shown); err != nil {
		t.Fatal(err)
	}
	if got := fmt.Sprint(shown); got != value {
		t.Errorf("the card %s has the value %s, not %s", card.Label, got, value)
	}
	for _, text := range texts {
		if card.Description == nil || !strings.Contains(*card.Description, text) {
			t.Errorf("the card %s doesn't say %q: %+v", card.Label, text, card.Description)
		}
	}
}

func TestThePluginConforms(t *testing.T) {
	schemas := os.DirFS(t.TempDir())
	halogentest.AssertPluginConforms(t, panel(backup.New[user]()), "backup", schemas)
	halogentest.AssertPluginConforms(t, panel(backup.New[user]().NavigationGroup("Administration")), "backup", schemas)
	halogentest.AssertPluginConforms(t, panel(backup.New[user]().Cluster(halogen.NewCluster("Support"))), "backup", schemas)
	checked := halogen.NewPanel("admin", func() auth.Ability[backup.CheckUser] {
		return func(context.Context, *backup.CheckUser) error { return nil }
	}).Renderer(react.New()).DatabaseNotifications(halogentest.FixtureNotifications()).Plugins(backup.New[backup.CheckUser]())
	halogentest.AssertPluginConforms(t, checked, "backup", schemas)
}

// The abilities that a role grants, by the names that the Rust crate's test
// expects too.
func TestThePanelListsThePluginsAbilitiesByName(t *testing.T) {
	admin := panel(backup.New[user]())
	// The list needs the panel booted, not the database that DATABASE_URL names.
	laraveltest.New(t, laravel.Options{Drivers: []db.Driver{sqlite.Driver}, Packages: []laravel.Package{admin}},
		laraveltest.Env(map[string]string{"DATABASE_URL": "sqlite::memory:"}))
	type listed struct {
		name        string
		takesRecord bool
	}
	var abilities []listed
	for _, ability := range admin.Abilities(t.Context()) {
		if ability.Subject != halogen.AbilitySubjectResource || ability.Slug != "backups" || ability.Label != "archives" {
			t.Errorf("%s guards %+v", ability.Name, ability)
		}
		abilities = append(abilities, listed{ability.Name, ability.TakesRecord})
	}
	expected := []listed{
		{"BackupPolicy::view_any", false},
		{"BackupPolicy::create", false},
		{"BackupPolicy::view", true},
		{"BackupPolicy::update", true},
		{"BackupPolicy::delete", true},
		{"DownloadArchive::authorize", true},
		{"BackUpNow::authorize", false},
	}
	if !slices.Equal(abilities, expected) {
		t.Errorf("the panel lists %v, want %v", abilities, expected)
	}
}

func TestTheListHasTheArchivesNewestFirstAndEachCardSaysWhatIsWrong(t *testing.T) {
	client := newApp(t)
	client.ActingAs(&bao).Get("/admin/backups").AssertOK().
		AssertProp("records.data.0.name", newer).
		AssertProp("records.data.1.name", older)

	destinations := cards[backup.DestinationCards[user]](t, client)
	if len(destinations) != 2 || destinations[0].Label != "shop on the backups disk" {
		t.Fatalf("the cards are %+v", destinations)
	}
	assertCard(t, destinations[0], "Unhealthy", "older than the monitor allows", ":size in total")
	var size int64
	if err := json.Unmarshal(destinations[0].DescriptionValues["size"].Value, &size); err != nil || size != 1024+large {
		t.Errorf("the archives take %d bytes: %v", size, err)
	}
	assertCard(t, destinations[1], "Unreachable", "The disk can't be read. The log has the details.")
}

// A check of the application's own, which the card counts and whose message
// it leaves to the log.
func TestACardCountsTheApplicationsOwnChecksThatFail(t *testing.T) {
	client := newApp(t, func(cfg *spatie.Config) {
		cfg.Monitors[0].Checks = append(cfg.Monitors[0].Checks, spatie.HealthCheckFunc(func(context.Context, spatie.Destination, []spatie.Backup) error {
			return errors.New("the archives aren't encrypted")
		}))
	})
	assertCard(t, cards[backup.DestinationCards[user]](t, client)[0], "Unhealthy",
		"The newest archive is older than the monitor allows. The destination fails one of the application's own checks. "+
			"The log has the details. Last backup :newest, :size in total.")
}

func TestAUserWhoCantSeeTheBackupsGetsNoneOfThem(t *testing.T) {
	client := newApp(t)
	client.ActingAs(&eve).Get("/admin/backups").AssertForbidden()
	halogentest.CallResourceAction(client.ActingAs(&eve).Client, "/admin/backups", "back-up-now", nil).AssertForbidden()
	confirmed := halogentest.WithPasswordConfirmed(client.ActingAs(&eve), &eve)
	halogentest.CallAction(confirmed.Client, record(newer), "download-archive", nil).AssertForbidden()
}

func TestADownloadStreamsTheArchiveBehindItsAbilityAndThePassword(t *testing.T) {
	client := newApp(t)
	halogentest.CallAction(client.ActingAs(&bao).Client, record(newer), "download-archive", nil).AssertForbidden()
	halogentest.CallAction(client.ActingAs(&ada).Client, record(newer), "download-archive", nil).AssertStatus(http.StatusLocked)

	confirmed := halogentest.WithPasswordConfirmed(client.ActingAs(&ada), &ada)
	started := halogentest.CallAction(confirmed.WithHeader("X-Inertia", "true").Client, record(newer), "download-archive", nil)
	started.AssertConflict()
	link := started.Header.Get("X-Inertia-Location")
	if link == "" {
		t.Fatal("the run has no link to the file")
	}
	client.ActingAs(&bao).Get(link).AssertNotFound()
	file := confirmed.Get(link).AssertOK().AssertDownload(newer)
	if got := len(file.Body); got != large {
		t.Errorf("the download has %d bytes", got)
	}
	halogentest.CallAction(confirmed.Client, "/admin/backups/"+hex.EncodeToString([]byte("backups:shop/"+newer)), "download-archive", nil).AssertNotFound()
}

// The application's configuration has no disk of the name "cold".
func TestADiskThatResolveDiskMakesDownloadsAndDeletes(t *testing.T) {
	client := newApp(t, func(cfg *spatie.Config) {
		cfg.Monitors[0].Disks = []string{"cold"}
		cfg.ResolveDisk = func(context.Context, string) (spatie.Disk, error) { return storage.Use("backups"), nil }
	})
	cold := func(name string) string {
		return "/admin/backups/" + keyOn("cold", name)
	}
	confirmed := halogentest.WithPasswordConfirmed(client.ActingAs(&ada), &ada)
	started := halogentest.CallAction(confirmed.WithHeader("X-Inertia", "true").Client, cold(older), "download-archive", nil)
	started.AssertConflict()
	confirmed.Get(started.Header.Get("X-Inertia-Location")).AssertOK().AssertDownload(older)

	halogentest.CallAction(client.ActingAs(&ada).From("/admin/backups").Client, cold(older), "delete", nil).AssertOK()
	if exists, err := storage.Use("backups").Exists(client.Context(), "shop/"+older); err != nil || exists {
		t.Errorf("the archive is there: %t, %v", exists, err)
	}
}

func TestTheNewestArchiveOfADestinationStays(t *testing.T) {
	client := newApp(t)
	halogentest.CallAction(client.ActingAs(&ada).Client, record(newer), "delete", nil).AssertForbidden()
	halogentest.CallAction(client.ActingAs(&bao).Client, record(older), "delete", nil).AssertForbidden()
	halogentest.CallAction(client.ActingAs(&ada).From("/admin/backups").Client, record(older), "delete", nil).AssertOK()
	for name, want := range map[string]bool{older: false, newer: true} {
		if exists, err := storage.Use("backups").Exists(client.Context(), "shop/"+name); err != nil || exists != want {
			t.Errorf("%s is there: %t, %v", name, exists, err)
		}
		if exists, err := (backup.Archives[user]{}).Exists(client.Context(), key(name)); err != nil || exists != want {
			t.Errorf("the store holds %s: %t, %v", name, exists, err)
		}
	}
}

func TestAnArchiveThatBecameTheNewestSinceTheListWasReadStays(t *testing.T) {
	client := newApp(t)
	client.ActingAs(&ada).Get("/admin/backups").AssertOK()
	if err := storage.Use("backups").Delete(client.Context(), "shop/"+newer); err != nil {
		t.Fatal(err)
	}
	ran := halogentest.CallAction(client.ActingAs(&ada).From("/admin/backups").Client, record(older), "delete", nil)
	halogentest.AssertNotified(t, ran, halogenschema.StatusDanger, "It is the newest archive of its destination.")
	if exists, err := storage.Use("backups").Exists(client.Context(), "shop/"+older); err != nil || !exists {
		t.Errorf("the archive is there: %t, %v", exists, err)
	}
}

// An archive that is gone since the list was read answers the framework's
// 404.
func TestAnArchiveGoneSinceTheListWasReadIsNotFound(t *testing.T) {
	client := newApp(t)
	client.ActingAs(&ada).Get("/admin/backups").AssertOK()
	if err := storage.Use("backups").Delete(client.Context(), "shop/"+older); err != nil {
		t.Fatal(err)
	}
	halogentest.CallAction(client.ActingAs(&ada).Client, record(older), "delete", nil).AssertNotFound()
}

// "Back up now" runs on the backups queue, one run at a time, and its
// notification tells the user how it went.
func TestBackUpNowMakesABackupOnItsQueueOneAtATime(t *testing.T) {
	client := newApp(t)
	halogentest.CallResourceAction(client.ActingAs(&bao).Client, "/admin/backups", "back-up-now", nil).AssertForbidden()
	fake := queuetest.New(client)
	notifications := notificationtest.New(client)
	press := func() *webtest.Response {
		return halogentest.CallResourceAction(client.ActingAs(&ada).From("/admin/backups").Client, "/admin/backups", "back-up-now", nil)
	}
	press().AssertProp("queuedRuns.0.label", "Back up now")
	halogentest.AssertNotified(t, press(), halogenschema.StatusWarning, "Back up now is running already")
	if batches := fake.Batches(); len(batches) != 1 || batches[0].Queue != "backups" {
		t.Fatalf("the presses queued %+v", batches)
	}

	finish(t, client, fake)
	halogentest.AssertDatabaseNotificationSent[*halogen.Notification](t, notifications, &ada, func(n halogenschema.Notification) bool {
		return n.Title == "The backup finished." && n.Status == halogenschema.StatusSuccess
	})
	client.ActingAs(&bao).Get("/admin/backups").AssertOK().AssertProp("records.total", 3)
}

// finish runs the last run's jobs, as a worker would, then its callback and
// the job that tells the user how it went.
func finish(t *testing.T, client *laraveltest.Client, fake *queuetest.Fake) {
	t.Helper()
	batch := halogentest.QueuedRun(t, fake, "backups")
	for _, job := range batch.Jobs {
		client.Attempt(job.(queue.Job)).AssertSucceeded()
	}
	halogentest.RunBatchFinally(t, client.Context(), batch, false)
	client.Attempt(halogentest.QueuedRunFinish(t, fake, "backups")).AssertSucceeded()
}

func TestAUserStartsFiveBackupsAnHourAtMost(t *testing.T) {
	client := newApp(t)
	fake := queuetest.New(client)
	notificationtest.New(client)
	press := func() *webtest.Response {
		return halogentest.CallResourceAction(client.ActingAs(&ada).From("/admin/backups").Client, "/admin/backups", "back-up-now", nil)
	}
	for range 5 {
		press().AssertOK()
		finish(t, client, fake)
	}
	press().AssertTooManyRequests()
}

func TestABackupThatFindsAnotherRunningMakesNone(t *testing.T) {
	client := newApp(t)
	fake := queuetest.New(client)
	notifications := notificationtest.New(client)
	halogentest.CallResourceAction(client.ActingAs(&ada).Client, "/admin/backups", "back-up-now", nil)
	// The lock that backup:run --isolated takes.
	held, err := cache.Lock("spatie.backup", time.Hour).Run(client.Context(), func(context.Context) error {
		finish(t, client, fake)

		return nil
	})
	if err != nil || !held {
		t.Fatalf("the lock is held: %t, %v", held, err)
	}
	halogentest.AssertDatabaseNotificationSent[*halogen.Notification](t, notifications, &ada, func(n halogenschema.Notification) bool {
		return n.Title == "No backup was made: another one was running." && n.Status == halogenschema.StatusWarning
	})
}

func TestAScheduledRunThatFailsShowsWhenAndLeavesWhyToTheLog(t *testing.T) {
	client := newApp(t)
	failure := spatie.BackupHasFailed{Err: errors.New("pg_dump isn't installed"), BackupName: "shop"}
	if err := event.Dispatch(client.Context(), failure); err != nil {
		t.Fatal(err)
	}
	assertCard(t, cards[backup.LastRun[user]](t, client)[0], "Failed", "It failed :failed. The log has the error.")
}

var errDumpFailed = errors.New("pg_dump isn't installed")

// "Back up now" that fails tells the user so in the plugin's words, reports
// the error, and the last run's card says when.
func TestBackUpNowThatFailsSaysSoAndReportsTheError(t *testing.T) {
	client := newApp(t, func(cfg *spatie.Config) {
		cfg.Run = func(context.Context, *spatie.Service, spatie.RunOptions) (spatie.Report, error) {
			return spatie.Report{}, errDumpFailed
		}
	})
	fake := queuetest.New(client)
	notifications := notificationtest.New(client)
	halogentest.CallResourceAction(client.ActingAs(&ada).Client, "/admin/backups", "back-up-now", nil)
	finish(t, client, fake)
	halogentest.AssertDatabaseNotificationSent[*halogen.Notification](t, notifications, &ada, func(n halogenschema.Notification) bool {
		return n.Title == "The backup failed." && n.Body != nil && *n.Body == "The log has the error." &&
			n.Status == halogenschema.StatusDanger
	})
	client.AssertReported(errDumpFailed)
	assertCard(t, cards[backup.LastRun[user]](t, client)[0], "Failed", "It failed :failed. The log has the error.")
}

func TestBackUpNowRunsForAsLongAsThePluginSays(t *testing.T) {
	var left time.Duration
	client := newAppOf(t,
		func(plugin *backup.Plugin[user]) { plugin.Timeout(30 * time.Minute) },
		func(cfg *spatie.Config) {
			cfg.Run = func(ctx context.Context, _ *spatie.Service, _ spatie.RunOptions) (spatie.Report, error) {
				if deadline, ok := ctx.Deadline(); ok {
					left = time.Until(deadline)
				}

				return spatie.Report{}, nil
			}
		},
	)
	fake := queuetest.New(client)
	notificationtest.New(client)
	halogentest.CallResourceAction(client.ActingAs(&ada).Client, "/admin/backups", "back-up-now", nil)
	finish(t, client, fake)
	if left <= 29*time.Minute || left > 30*time.Minute {
		t.Errorf("the backup had %s left", left)
	}
}

func TestTheSidebarCountsTheDestinationsThatBackupMonitorFoundUnhealthy(t *testing.T) {
	client := newApp(t)
	client.Command("backup:monitor")
	client.ActingAs(&bao).Get("/admin/backups").AssertOK().
		ReloadOnly("navigationBadges").AssertOK().
		AssertProp("navigationBadges", map[string]any{"/admin/backups": map[string]any{"label": "2", "color": "danger"}})
}

func TestThePluginBringsItsVietnamese(t *testing.T) {
	ctx := lang.WithLocale(newApp(t).Context(), "vi")
	if label := lang.Get(ctx, "Backups"); label != "Sao lưu" {
		t.Errorf("the label is %q", label)
	}
}
