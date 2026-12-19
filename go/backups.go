package backup

import (
	"context"
	"errors"
	"io"
	"strconv"
	"time"

	laravel "go.laravel.com"
	"go.laravel.com/rate"

	"halogenhq.dev/halogen"
	"halogenhq.dev/halogen/action"
	"halogenhq.dev/halogen/schema"
	"halogenhq.dev/halogen/table"
	"halogenhq.dev/halogen/widgets"
)

// BackUpNow makes a whole backup on the backups queue, as backup:run
// --isolated makes it, one at a time and for six hours at most. The page
// follows it, and its notification says how it went.
type BackUpNow[U User] struct{}

// Definition queues the action on the backups queue, one run at a time.
func (BackUpNow[U]) Definition(d *action.Definition[struct{}, struct{}]) *action.Definition[struct{}, struct{}] {
	return d.Label(Catalog.Label(textBackUpNow)).
		Icon(schema.IconDatabaseBackup).
		RateLimit(rate.PerHour(5)).
		RequiresConfirmation().
		ModalDescription(Catalog.Label(textBackUpNowDescription)).
		Queue("backups").
		Timeout(6 * time.Hour).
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

		return action.Notify(halogen.NewNotification(Catalog.Message(ctx, textBackUpNowFailed)).
			Body(Catalog.Message(ctx, textBackUpNowFailedBody)).
			Status(schema.StatusDanger)), nil
	case !made:
		return action.Notify(halogen.NewNotification(Catalog.Message(ctx, textBackUpNowSkipped)).Status(schema.StatusWarning)), nil
	}

	return action.Success(Catalog.Message(ctx, textBackUpNowMade)), nil
}

// DownloadArchive streams an archive from its disk, once the user has
// confirmed their password.
type DownloadArchive[U User] struct{}

// Definition labels the action.
func (DownloadArchive[U]) Definition(d *action.Definition[Archive, struct{}]) *action.Definition[Archive, struct{}] {
	return d.Label(Catalog.Label(textDownload)).Icon(schema.IconDownload).Downloads().RequiresPasswordConfirmation()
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

func backupsResource[U User]() *halogen.StoreResource[Archive, U] {
	return halogen.NewStoreResource(Archives[U]{}, func(a *Archive) *string { return &a.ID }).
		Slug("backups").
		Policy(policy[U]()).
		ModelLabel(Catalog.Label(textArchive)).
		PluralModelLabel(Catalog.Label(textArchives)).
		NavigationLabel(Catalog.Label(textBackups)).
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
				table.NewTextColumn(&a.Name).Label(Catalog.Label(textArchiveColumn)).Searchable().Sortable(),
				table.NewTextColumn(&a.Disk).Label(Catalog.Label(textDiskColumn)).Badge().Searchable().Sortable(),
				table.NewTextColumn(&a.Size).Label(Catalog.Label(textSizeColumn)).
					DivideBy(1<<20).Numeric(2).Suffix(Catalog.Label(textMegabytes)).Sortable(),
				table.NewTextColumn(&a.MadeAt).Label(Catalog.Label(textMadeColumn)).Since().DateTimeTooltip().Sortable(),
			).
				DefaultSort(&a.MadeAt, table.SortDirectionDesc).
				Poll(10*time.Second).
				EmptyStateHeading(Catalog.Label(textEmptyHeading)).
				EmptyStateDescription(Catalog.Label(textEmptyDescription)).
				EmptyStateIcon(schema.IconDatabaseBackup).
				Paginated(25, 50, 100)
		}).
		HeaderWidgets(
			widgets.New(LastRun[U]{}).Poll(10*time.Second),
			widgets.New(DestinationCards[U]{}).Poll(10*time.Second),
		).
		IndexHeaderActions(action.NewResourceAction(BackUpNow[U]{})).
		RecordActions(action.NewRecordAction(DownloadArchive[U]{}), action.NewDeleteAction()).
		// Each deletion reads the disks, and a selection could take all but one archive at a press.
		ToolbarActions()
}
