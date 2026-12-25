<?php

declare(strict_types=1);

namespace Halogen\Backup;

use Halogen\Action\DeleteAction;
use Halogen\Eloquent\Column;
use Halogen\Eloquent\Columns;
use Halogen\Form\Form;
use Halogen\HasNavigationBadge;
use Halogen\Resource;
use Halogen\Schema\Color;
use Halogen\Schema\Icon;
use Halogen\Schema\NavigationBadge;
use Halogen\Table\Table;
use Halogen\Table\TextColumn;
use SortDirection;

/** @extends \Halogen\Resource<Archive> */
final class ArchiveResource extends Resource implements HasNavigationBadge
{
    private const int POLL_SECONDS = 10;

    protected string $model = Archive::class;

    protected ?string $recordStore = Archives::class;

    public function __construct(private readonly Backup $plugin, private readonly Destinations $destinations) {}

    public function slug(): string
    {
        return 'backups';
    }

    public function modelLabel(): string
    {
        return __('archive');
    }

    public function pluralModelLabel(): string
    {
        return __('archives');
    }

    public function navigationLabel(): string
    {
        return __('Backups');
    }

    public function navigationIcon(): Icon
    {
        return Icon::DatabaseBackup;
    }

    public function navigationGroup(): ?string
    {
        return $this->plugin->navigationGroup;
    }

    public function cluster(): ?string
    {
        return $this->plugin->cluster;
    }

    public function navigationBadge(): ?NavigationBadge
    {
        $count = $this->destinations->unhealthy();

        return $count === 0 ? null : new NavigationBadge((string) $count, Color::Danger);
    }

    public function recordTitle(Columns $archive): Column
    {
        return $archive->name;
    }

    public function hasCreatePage(): bool
    {
        return false;
    }

    public function hasEditPage(): bool
    {
        return false;
    }

    public function hasViewPage(): bool
    {
        return false;
    }

    public function form(Columns $archive): Form
    {
        return Form::make([]);
    }

    public function table(Columns $archive): Table
    {
        return Table::make([
            TextColumn::make($archive->name)->label(__('Archive'))->searchable()->sortable(),
            TextColumn::make($archive->disk)->label(__('Disk'))->badge()->searchable()->sortable(),
            TextColumn::make($archive->size)->label(__('Size'))->divideBy(1 << 20)->numeric(2)->suffix(' MB')->sortable(),
            TextColumn::make($archive->made_at)->label(__('Made'))->since()->dateTooltip()->sortable(),
        ])
            ->defaultSort($archive->made_at, SortDirection::Descending)
            ->poll(self::POLL_SECONDS)
            // Each deletion reads the disks, and a selection could take all but one archive at a press.
            ->recordActions([DownloadArchive::class, DeleteAction::make()])
            ->emptyStateHeading(__('No archives'))
            ->emptyStateDescription(__('Back up now, or schedule backup:run.'))
            ->emptyStateIcon(Icon::DatabaseBackup)
            ->paginated([25, 50, 100]);
    }

    public function indexHeaderActions(): array
    {
        return [BackUpNow::class];
    }

    public function headerWidgets(): array
    {
        return [LastRun::make()->poll(self::POLL_SECONDS), DestinationCards::make()->poll(self::POLL_SECONDS)];
    }
}
