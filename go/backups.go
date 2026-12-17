package backup

import (
	"context"
	"encoding/json/v2"
	"errors"
	"io"
	"strconv"
	"time"

	"go.laravel.com/queue"
	"go.laravel.com/rate"

	"halogenhq.dev/halogen"
	"halogenhq.dev/halogen/action"
	"halogenhq.dev/halogen/form"
	"halogenhq.dev/halogen/schema"
	"halogenhq.dev/halogen/table"
	"halogenhq.dev/halogen/widgets"
)

// BackUpNow queues a whole backup, as backup:run --isolated makes it.
type BackUpNow[U User] struct{ queue string }

// Definition labels the action.
func (BackUpNow[U]) Definition(d *action.Definition[struct{}, struct{}]) *action.Definition[struct{}, struct{}] {
	return d.Label(catalog.Label(textBackUpNow)).
		Icon(schema.IconDatabaseBackup).
		RateLimit(rate.PerHour(5)).
		RequiresConfirmation().
		ModalDescription(catalog.Label(textBackUpNowDescription))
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
		busy := halogen.NewNotification(catalog.Message(ctx, textBackUpNowBusy)).Status(schema.StatusWarning)

		return action.Notify(busy), nil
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

	return action.Success(catalog.Message(ctx, textBackUpNowQueued)), nil
}

// The user's name as the application encodes it, or else their key, until the
// panel names its users for plugins.
func nameOf[U User](user *U) string {
	var named struct {
		Name string `json:"name"`
	}
	if data, err := json.Marshal(user); err == nil && json.Unmarshal(data, &named) == nil && named.Name != "" {
		return named.Name
	}

	return (*user).AuthIdentifier()
}

// DownloadArchive streams an archive from its disk, once the user has
// confirmed their password.
type DownloadArchive[U User] struct{}

// Definition labels the action.
func (DownloadArchive[U]) Definition(d *action.Definition[Archive, struct{}]) *action.Definition[Archive, struct{}] {
	return d.Label(catalog.Label(textDownload)).Icon(schema.IconDownload).Downloads().RequiresPasswordConfirmation()
}

// Authorize lets the users who may have the whole database download it.
func (DownloadArchive[U]) Authorize(ctx context.Context, user *U, _ *Archive) error {
	return Download[U]()(ctx, user)
}

// Handle streams the archive.
func (DownloadArchive[U]) Handle(ctx context.Context, archive *Archive, _ *U, _ struct{}) (*action.Result, error) {
	file, err := archive.open(ctx)
	if err != nil {
		return nil, err
	}

	return action.Download(archive.Name, func(w io.Writer) (err error) {
		defer func() { err = errors.Join(err, file.Close()) }()
		_, err = io.Copy(w, file)

		return err
	}), nil
}

func backupsResource[U User](queue string) *halogen.StoreResource[Archive, U] {
	return halogen.NewStoreResource(Archives[U]{}, func(a *Archive) *string { return &a.ID }).
		Slug("backups").
		Policy(policy[U]()).
		ModelLabel(catalog.Label(textArchive)).
		PluralModelLabel(catalog.Label(textArchives)).
		NavigationLabel(catalog.Label(textBackups)).
		NavigationIcon(schema.IconDatabaseBackup).
		NavigationBadgeFunc(func(ctx context.Context, _ *U) (*schema.NavigationBadge, error) {
			count, err := unhealthy(ctx)
			if err != nil || count == 0 {
				return nil, err
			}

			return &schema.NavigationBadge{Label: strconv.Itoa(count), Color: schema.ColorDanger}, nil
		}).
		RecordTitleAttribute(func(a *Archive) *string { return &a.Name }).
		WithoutCreatePage().
		WithoutEditPage().
		WithoutViewPage().
		Form(func(*Archive) *form.Form { return form.New() }).
		Table(func(a *Archive) *table.Table {
			return table.New(
				table.NewTextColumn(&a.Name).Label(catalog.Label(textArchiveColumn)).Searchable().Sortable(),
				table.NewTextColumn(&a.Disk).Label(catalog.Label(textDiskColumn)).Badge().Searchable().Sortable(),
				table.NewTextColumn(&a.Size).Label(catalog.Label(textSizeColumn)).
					DivideBy(1<<20).Numeric(2).Suffix(catalog.Label(textMegabytes)).Sortable(),
				table.NewTextColumn(&a.MadeAt).Label(catalog.Label(textMadeColumn)).Since().DateTimeTooltip().Sortable(),
			).
				DefaultSort(&a.MadeAt, table.SortDirectionDesc).
				Poll(10*time.Second).
				EmptyStateHeading(catalog.Label(textEmptyHeading)).
				EmptyStateDescription(catalog.Label(textEmptyDescription)).
				EmptyStateIcon(schema.IconDatabaseBackup).
				Paginated(25, 50, 100)
		}).
		HeaderWidgets(
			widgets.New(LastRun[U]{}).Poll(10*time.Second),
			widgets.New(DestinationCards[U]{}).Poll(10*time.Second),
		).
		IndexHeaderActions(action.NewResourceAction(BackUpNow[U]{queue: queue})).
		RecordActions(action.NewRecordAction(DownloadArchive[U]{}), action.NewDeleteAction()).
		// Each deletion reads the disks, and a selection could take all but one archive at a press.
		ToolbarActions()
}
