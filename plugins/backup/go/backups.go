package backup

import (
	"context"
	"errors"
	"io"
	"strconv"
	"time"

	laravel "go.laravel.com"
	"go.laravel.com/lang"
	"go.laravel.com/rate"

	"halogenhq.dev/halogen"
	"halogenhq.dev/halogen/action"
	"halogenhq.dev/halogen/schema"
	"halogenhq.dev/halogen/table"
	"halogenhq.dev/halogen/widgets"
)

const defaultTimeout = 6 * time.Hour

// BackUpNow makes a whole backup on the backups queue, as backup:run
// --isolated makes it, one at a time and for as long as Plugin.Timeout says,
// six hours by default. The page follows it, and its notification says how it
// went.
type BackUpNow[U User] struct{ timeout time.Duration }

// Definition queues the action on the backups queue, one run at a time.
func (b BackUpNow[U]) Definition(d *action.Definition[struct{}, struct{}]) *action.Definition[struct{}, struct{}] {
	return d.Label("Back up now").
		Icon(schema.IconDatabaseBackup).
		RateLimit(rate.PerHour(5)).
		RequiresConfirmation().
		ModalDescription("The databases and the files are backed up in the background. You may leave this page.").
		Queue("backups").
		Timeout(b.timeout).
		WithoutOverlapping()
}

// Authorize lets the users who change the backups make one.
func (BackUpNow[U]) Authorize(ctx context.Context, user *U) error { return Manage[U]()(ctx, user) }

// Handle makes the backup, and tells how it went.
func (BackUpNow[U]) Handle(ctx context.Context, _ *U, _ struct{}) (*action.Result, error) {
	made, err := makeBackup(ctx)
	switch {
	case err != nil:
		laravel.Report(ctx, err)

		return action.Notify(halogen.NewNotification(lang.Get(ctx, "The backup failed.")).
			Body(lang.Get(ctx, "The log has the error.")).
			Status(schema.StatusDanger)), nil
	case !made:
		return action.Notify(halogen.NewNotification(lang.Get(ctx, "No backup was made: another one was running.")).Status(schema.StatusWarning)), nil
	}

	return action.Success(lang.Get(ctx, "The backup finished.")), nil
}

// DownloadArchive streams an archive from its disk, once the user has
// confirmed their password.
type DownloadArchive[U User] struct{}

// Definition labels the action.
func (DownloadArchive[U]) Definition(d *action.Definition[Archive, struct{}]) *action.Definition[Archive, struct{}] {
	return d.Label("Download").Icon(schema.IconDownload).Downloads().RequiresPasswordConfirmation()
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

func backupsResource[U User](timeout time.Duration) *halogen.StoreResource[Archive, U] {
	return halogen.NewStoreResource(Archives[U]{}, func(a *Archive) *string { return &a.ID }).
		Slug("backups").
		Policy(policy[U]()).
		ModelLabel("archive").
		PluralModelLabel("archives").
		NavigationLabel("Backups").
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
		Table(func(a *Archive) *table.Table {
			return table.New(
				table.NewTextColumn(&a.Name).Label("Archive").Searchable().Sortable(),
				table.NewTextColumn(&a.Disk).Label("Disk").Badge().Searchable().Sortable(),
				table.NewTextColumn(&a.Size).Label("Size").
					DivideBy(1_000_000).Numeric(2).Suffix(" MB").Sortable(),
				table.NewTextColumn(&a.MadeAt).Label("Made").Since().DateTimeTooltip().Sortable(),
			).
				DefaultSort(&a.MadeAt, table.SortDirectionDesc).
				Poll(10*time.Second).
				EmptyStateHeading("No archives").
				EmptyStateDescription("Back up now to make the first one.").
				EmptyStateIcon(schema.IconDatabaseBackup).
				Paginated(25, 50, 100)
		}).
		HeaderWidgets(
			widgets.New(LastRun[U]{}).Poll(10*time.Second),
			widgets.New(DestinationCards[U]{}).Poll(10*time.Second),
		).
		IndexHeaderActions(action.NewResourceAction(BackUpNow[U]{timeout: timeout})).
		RecordActions(action.NewRecordAction(DownloadArchive[U]{}), action.NewDeleteAction()).
		// Each deletion reads the disks, and a selection could take all but one archive at a press.
		ToolbarActions()
}
