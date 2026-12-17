package backup

import (
	"cmp"
	"context"
	"encoding/hex"
	"encoding/json/v2"
	"errors"
	"io"
	"net/http"
	"path"
	"slices"
	"strconv"
	"strings"
	"time"

	spatie "github.com/spatie/laravel-backup-go"
	"go.laravel.com/queue"
	"go.laravel.com/rate"
	"go.laravel.com/storage"
	"go.laravel.com/web"

	"halogenhq.dev/halogen"
	"halogenhq.dev/halogen/action"
	"halogenhq.dev/halogen/form"
	"halogenhq.dev/halogen/schema"
	"halogenhq.dev/halogen/table"
	"halogenhq.dev/halogen/widgets"
)

// Backup is an archive on a disk, as it was read.
type Backup struct {
	// ID is the disk and the path in hexadecimal, since a path has slashes and
	// a route's key has none.
	ID string `json:"id"`
	// Name is the archive's path in its backup's directory.
	Name       string    `json:"name"`
	BackupName string    `json:"backup_name"`
	Disk       string    `json:"disk"`
	Size       int64     `json:"size"`
	MadeAt     time.Time `json:"made_at"`
	// IsNewest reports whether it is the last one of its destination.
	IsNewest bool `json:"is_newest"`
}

func (b *Backup) path() string { return b.BackupName + "/" + b.Name }

func backupsOf(statuses []spatie.Status) []Backup {
	var backups []Backup
	for _, status := range statuses {
		for i, stored := range status.Backups {
			backups = append(backups, Backup{
				ID:   hex.EncodeToString([]byte(status.Disk + ":" + stored.Path)),
				Name: strings.TrimPrefix(stored.Path, status.Name+"/"), BackupName: status.Name, Disk: status.Disk,
				Size: stored.Size, MadeAt: stored.Date, IsNewest: i == 0,
			})
		}
	}

	return backups
}

// Backups lists, finds and deletes the archives of every monitored
// destination.
type Backups[U User] struct{}

// Capabilities returns the columns that the list sorts by, and that it
// searches.
func (Backups[U]) Capabilities() halogen.SourceCapabilities {
	return halogen.SourceCapabilities{Sortable: []string{"id", "name", "disk", "size", "made_at"}, Searchable: true}
}

// Records returns the page of archives that query asks for.
func (Backups[U]) Records(ctx context.Context, query halogen.SourceQuery, _ *U) (halogen.SourcePage[Backup], error) {
	var page halogen.SourcePage[Backup]
	statuses, err := destinations(ctx)
	if err != nil {
		return page, err
	}
	search := strings.ToLower(query.Search)
	found := slices.DeleteFunc(backupsOf(statuses), func(b Backup) bool {
		return !strings.Contains(strings.ToLower(b.Name+"\n"+b.BackupName+"\n"+b.Disk), search)
	})
	slices.SortFunc(found, func(a, b Backup) int {
		for _, sort := range query.Sort {
			order := compare(a, b, sort.Name)
			if sort.Descending {
				order = -order
			}
			if order != 0 {
				return order
			}
		}

		return 0
	})
	page.Total = new(len(found))
	start := min(query.Offset(), len(found))
	page.Rows = found[start:min(start+query.PerPage, len(found))]

	return page, nil
}

func compare(a, b Backup, column string) int {
	switch column {
	case "name":
		return cmp.Compare(a.Name, b.Name)
	case "disk":
		return cmp.Compare(a.Disk, b.Disk)
	case "size":
		return cmp.Compare(a.Size, b.Size)
	case "made_at":
		return a.MadeAt.Compare(b.MadeAt)
	default:
		return cmp.Compare(a.ID, b.ID)
	}
}

// Find returns the archive whose ID is key, or nil.
func (Backups[U]) Find(ctx context.Context, key string, _ *U) (*Backup, error) {
	statuses, err := destinations(ctx)
	if err != nil {
		return nil, err
	}

	return withID(backupsOf(statuses), key), nil
}

// Exists reports whether an archive's ID is key. Whoever may list the
// backups finds every one, so one that Find doesn't give is gone.
func (Backups[U]) Exists(ctx context.Context, key string) (bool, error) {
	statuses, err := destinations(ctx)
	if err != nil {
		return false, err
	}

	return withID(backupsOf(statuses), key) != nil, nil
}

func withID(backups []Backup, id string) *Backup {
	for i := range backups {
		if backups[i].ID == id {
			return &backups[i]
		}
	}

	return nil
}

// Delete deletes the archive, as the disks have it now and whatever the list
// showed, unless it is the last one of its destination.
func (Backups[U]) Delete(ctx context.Context, key string, _ *U) error {
	statuses, err := read(ctx)
	if err != nil {
		return err
	}
	stored := withID(backupsOf(statuses), key)
	if stored == nil {
		return web.Errorf(http.StatusNotFound, "Not Found")
	}
	if stored.IsNewest {
		return web.Errorf(http.StatusConflict, "%s", lastOne)
	}
	if err := storage.Use(stored.Disk).Delete(ctx, stored.path()); err != nil {
		return err
	}

	return forget(ctx)
}

// BackUpNow queues a whole backup, as backup:run --isolated makes it.
type BackUpNow[U User] struct{ queue string }

// Definition labels the action.
func (BackUpNow[U]) Definition(d *action.Definition[struct{}, struct{}]) *action.Definition[struct{}, struct{}] {
	return d.Label("Back up now").
		Icon(schema.IconDatabaseBackup).
		RateLimit(rate.PerHour(5)).
		RequiresConfirmation().
		ModalDescription("It backs up the databases and the files on the queue, and this page follows it.")
}

// Authorize lets the users who change the backups make one.
func (BackUpNow[U]) Authorize(ctx context.Context, user *U) error { return Manage[U]()(ctx, user) }

// Handle queues the backup, unless one is on its way.
func (a BackUpNow[U]) Handle(ctx context.Context, user *U, _ struct{}) (*action.Result, error) {
	run, ran, err := lastRun(ctx)
	if err != nil {
		return nil, err
	}
	if ran && run.IsOn() {
		return action.Notify(halogen.NewNotification("A backup is on its way already.").Status(schema.StatusWarning)), nil
	}
	by := nameOf(user)
	if err := keepRun(ctx, by, RunStateQueued, ""); err != nil {
		return nil, err
	}
	if a.queue == "" {
		_, err = queue.Dispatch(ctx, MakeBackup{By: by})
	} else {
		_, err = queue.OnQueue(a.queue).Dispatch(ctx, MakeBackup{By: by})
	}
	if err != nil {
		return nil, errors.Join(err, keepRun(ctx, by, RunStateFailed, err.Error()))
	}

	return action.Success("The backup is on its way."), nil
}

func nameOf[U User](user *U) string {
	var named struct {
		Name string `json:"name"`
	}
	data, err := json.Marshal(user)
	if err == nil {
		err = json.Unmarshal(data, &named)
	}
	if err != nil || named.Name == "" {
		return "a user of the panel"
	}

	return named.Name
}

// DownloadBackup streams an archive from its disk, once the user has confirmed
// their password.
type DownloadBackup[U User] struct{}

// Definition labels the action.
func (DownloadBackup[U]) Definition(d *action.Definition[Backup, struct{}]) *action.Definition[Backup, struct{}] {
	return d.Label("Download").Icon(schema.IconDownload).Downloads().RequiresPasswordConfirmation()
}

// Authorize lets the users who may have the whole database download it.
func (DownloadBackup[U]) Authorize(ctx context.Context, user *U, _ *Backup) error {
	return Download[U]()(ctx, user)
}

// Handle streams the archive.
func (DownloadBackup[U]) Handle(ctx context.Context, backup *Backup, _ *U, _ struct{}) (*action.Result, error) {
	write, err := stream(ctx, storage.Use(backup.Disk), backup.path())
	if err != nil {
		return nil, err
	}

	return action.Download(path.Base(backup.Name), write), nil
}

func stream(ctx context.Context, disk *storage.Disk, name string) (func(w io.Writer) error, error) {
	file, err := disk.ReadStream(ctx, name)
	if err != nil {
		return nil, err
	}

	return func(w io.Writer) (err error) {
		defer func() { err = errors.Join(err, file.Close()) }()
		_, err = io.Copy(w, file)

		return err
	}, nil
}

func backupsResource[U User](queue string) *halogen.StoreResource[Backup, U] {
	return halogen.NewStoreResource(Backups[U]{}, func(b *Backup) *string { return &b.ID }).
		Policy(policy[U]()).
		NavigationIcon(schema.IconDatabaseBackup).
		NavigationBadgeFunc(func(ctx context.Context, _ *U) (*schema.NavigationBadge, error) {
			count, err := unhealthy(ctx)
			if err != nil || count == 0 {
				return nil, err
			}

			return &schema.NavigationBadge{Label: strconv.Itoa(count), Color: schema.ColorDanger}, nil
		}).
		RecordTitleAttribute(func(b *Backup) *string { return &b.Name }).
		WithoutCreatePage().
		WithoutEditPage().
		WithoutViewPage().
		Form(func(*Backup) *form.Form { return form.New() }).
		Table(func(b *Backup) *table.Table {
			return table.New(
				table.NewTextColumn(&b.Name).Label("Archive").Searchable().Sortable(),
				table.NewTextColumn(&b.Disk).Badge().Searchable().Sortable(),
				table.NewTextColumn(&b.Size).DivideBy(1<<20).Numeric(2).Suffix(" MB").Sortable(),
				table.NewTextColumn(&b.MadeAt).Label("Made").Since().DateTimeTooltip().Sortable(),
			).
				DefaultSort(&b.MadeAt, table.SortDirectionDesc).
				Poll(10*time.Second).
				EmptyStateHeading("No backups").
				EmptyStateDescription("Back up now, or schedule backup:run.").
				EmptyStateIcon(schema.IconDatabaseBackup).
				Paginated(25, 50, 100)
		}).
		HeaderWidgets(
			widgets.New(LastRun[U]{}).Poll(10*time.Second),
			widgets.New(DestinationCards[U]{}).Poll(10*time.Second),
		).
		IndexHeaderActions(action.NewResourceAction(BackUpNow[U]{queue: queue})).
		RecordActions(action.NewRecordAction(DownloadBackup[U]{}), action.NewDeleteAction()).
		ToolbarActions()
}
