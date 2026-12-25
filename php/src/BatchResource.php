<?php

declare(strict_types=1);

namespace Halogen\Operations;

use Halogen\Action\ViewAction;
use Halogen\Eloquent\Column;
use Halogen\Eloquent\Columns;
use Halogen\Entries\Infolist;
use Halogen\Entries\TextEntry;
use Halogen\Form\Form;
use Halogen\Resource;
use Halogen\Schema\Icon;
use Halogen\Table\Table;
use Halogen\Table\TextColumn;
use SortDirection;

/** @extends \Halogen\Resource<Batch> */
final class BatchResource extends Resource
{
    use PlacedByPlugin;

    protected string $model = Batch::class;

    protected ?string $recordStore = Batches::class;

    public function modelLabel(): string
    {
        return __('batch');
    }

    public function pluralModelLabel(): string
    {
        return __('batches');
    }

    public function navigationLabel(): string
    {
        return __('Batches');
    }

    public function navigationIcon(): Icon
    {
        return Icon::Boxes;
    }

    public function navigationSort(): int
    {
        return 3;
    }

    public function recordTitle(Columns $batch): Column
    {
        return $batch->name;
    }

    public function hasCreatePage(): bool
    {
        return false;
    }

    public function hasEditPage(): bool
    {
        return false;
    }

    public function form(Columns $batch): Form
    {
        return Form::make([]);
    }

    public function table(Columns $batch): Table
    {
        return Table::make([
            TextColumn::make($batch->name)->label(__('Name'))->placeholder(__('Unnamed'))->searchable(),
            TextColumn::make($batch->state)->label(__('State'))->badge(),
            TextColumn::make($batch->progress)->label(__('Progress'))->suffix('%'),
            TextColumn::make($batch->total_jobs)->label(__('Jobs')),
            TextColumn::make($batch->failed_jobs)->label(__('Failed jobs')),
            TextColumn::make($batch->created_at)->label(__('Dispatched'))->since()->sortable(),
        ])
            ->defaultSort($batch->created_at, SortDirection::Descending)
            ->recordActions([ViewAction::make(), RetryBatch::class, CancelBatch::class])
            ->poll(10)
            ->emptyStateHeading(__('No batches'))
            ->emptyStateIcon(Icon::Boxes)
            ->paginated([25, 50, 100]);
    }

    public function infolist(Columns $batch): Infolist
    {
        return Infolist::make([
            TextEntry::make($batch->name)->label(__('Name'))->placeholder(__('Unnamed')),
            TextEntry::make($batch->state)->label(__('State'))->badge(),
            TextEntry::make($batch->progress)->label(__('Progress'))->suffix('%'),
            TextEntry::make($batch->total_jobs)->label(__('Jobs')),
            TextEntry::make($batch->failed_jobs)->label(__('Failed jobs')),
            TextEntry::make($batch->created_at)->label(__('Dispatched'))->dateTime(),
            TextEntry::make($batch->finished_at)->label(__('Finished at'))->dateTime()->placeholder(__('Not yet')),
        ]);
    }

    public function viewHeaderActions(Columns $batch): array
    {
        return [RetryBatch::class, CancelBatch::class];
    }
}
