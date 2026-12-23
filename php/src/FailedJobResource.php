<?php

declare(strict_types=1);

namespace Halogen\Operations;

use Halogen\Action\DeleteAction;
use Halogen\Action\DeleteBulkAction;
use Halogen\Action\ViewAction;
use Halogen\Eloquent\Column;
use Halogen\Eloquent\Columns;
use Halogen\Entries\Infolist;
use Halogen\Entries\TextEntry;
use Halogen\Form\Form;
use Halogen\HasNavigationBadge;
use Halogen\Resource;
use Halogen\Schema\Color;
use Halogen\Schema\Icon;
use Halogen\Schema\NavigationBadge;
use Halogen\Table\Table;
use Halogen\Table\TextColumn;
use SortDirection;

/** @extends \Halogen\Resource<FailedJob> */
final class FailedJobResource extends Resource implements HasNavigationBadge
{
    use PlacedByPlugin;

    protected string $model = FailedJob::class;

    protected ?string $recordStore = FailedJobs::class;

    public function modelLabel(): string
    {
        return __('failed job');
    }

    public function pluralModelLabel(): string
    {
        return __('failed jobs');
    }

    public function navigationLabel(): string
    {
        return __('Failed jobs');
    }

    public function navigationIcon(): Icon
    {
        return Icon::CircleX;
    }

    public function navigationSort(): int
    {
        return 2;
    }

    public function navigationBadge(): ?NavigationBadge
    {
        $count = app(FailedJobs::class)->count();

        return $count === 0 ? null : new NavigationBadge((string) $count, Color::Danger);
    }

    public function recordTitle(Columns $job): Column
    {
        return $job->job;
    }

    public function hasCreatePage(): bool
    {
        return false;
    }

    public function hasEditPage(): bool
    {
        return false;
    }

    public function form(Columns $job): Form
    {
        return Form::make([]);
    }

    public function table(Columns $job): Table
    {
        return Table::make([
            TextColumn::make($job->job)->label(__('Job'))->placeholder(__('Unknown')),
            TextColumn::make($job->queue)->label(__('Queue'))->badge()->searchable(),
            TextColumn::make($job->connection)->label(__('Connection')),
            TextColumn::make($job->failed_at)->label(__('Failed at'))->since()->sortable(),
        ])
            ->defaultSort($job->failed_at, SortDirection::Descending)
            ->searchPlaceholder(__('Search queues and errors'))
            ->recordActions([ViewAction::make(), RetryJob::class, DeleteAction::make()])
            // After an outage hundreds of jobs fail at once, and they go or run again together.
            ->toolbarActions([RetryJobs::class, DeleteBulkAction::make()])
            ->emptyStateHeading(__('No failed jobs'))
            ->emptyStateDescription(__('A job comes here once it has used up its tries.'))
            ->emptyStateIcon(Icon::CircleCheck)
            ->paginated([25, 50, 100]);
    }

    public function infolist(Columns $job): Infolist
    {
        return Infolist::make([
            TextEntry::make($job->job)->label(__('Job'))->placeholder(__('Unknown')),
            TextEntry::make($job->queue)->label(__('Queue')),
            TextEntry::make($job->connection)->label(__('Connection')),
            TextEntry::make($job->failed_at)->label(__('Failed at'))->dateTime(),
            TextEntry::make($job->error)->label(__('Error'))->columnSpanFull(),
        ]);
    }

    public function viewHeaderActions(Columns $job): array
    {
        return [RetryJob::class, DeleteAction::make()];
    }
}
