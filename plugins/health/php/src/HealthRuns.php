<?php

declare(strict_types=1);

namespace Halogen\Health;

use Halogen\Eloquent\Columns;
use Halogen\Schema\DateFormat;
use Halogen\Table\SourcePage;
use Halogen\Table\SourceQuery;
use Halogen\Table\Table;
use Halogen\Table\TableSource;
use Halogen\Table\TextColumn;
use Illuminate\Support\Collection;
use SortDirection;
use Spatie\Health\Health;
use Spatie\Health\Models\HealthCheckResultHistoryItem;
use Spatie\Health\ResultStores\EloquentHealthResultStore;
use stdClass;

/**
 * The runs that laravel-health's database store keeps. An application that keeps its results elsewhere has none here.
 *
 * @extends TableSource<HealthRun>
 */
final class HealthRuns extends TableSource
{
    protected string $model = HealthRun::class;

    public function __construct(private readonly Health $health) {}

    public function table(Columns $run): Table
    {
        return Table::make([
            TextColumn::make($run->finished_at)->label(__('Finished at'))->dateTime()->dateTooltip(DateFormat::Since),
            TextColumn::make($run->status)->label(__('Status'))->badge(),
            TextColumn::make($run->problems)->label(__('Needs attention'))->placeholder(__('Nothing')),
        ])
            ->heading(__('Past runs'))
            ->defaultSort($run->id, SortDirection::Descending)
            ->emptyStateHeading(__('No runs kept'))
            ->emptyStateDescription(__('Run the checks, or schedule health:check, to see how they change over time.'))
            ->paginated([10, 25, 50]);
    }

    public function sortable(Columns $run): array
    {
        return [$run->id];
    }

    public function records(SourceQuery $query): SourcePage
    {
        if (! $this->health->resultStores()->contains(fn (object $store): bool => $store instanceof EloquentHealthResultStore)) {
            return new SourcePage([], total: 0);
        }

        /** @var class-string<HealthCheckResultHistoryItem> $items */
        $items = EloquentHealthResultStore::determineHistoryItemModel();
        $batches = $items::query()
            ->groupBy('batch')
            ->selectRaw('batch, max(id) as id, max(ended_at) as ended_at')
            ->orderBy('id', ($query->sort['id'] ?? SortDirection::Descending) === SortDirection::Ascending ? 'asc' : 'desc')
            ->offset($query->offset())
            ->limit($query->perPage)
            ->toBase()
            ->get();
        $results = $items::query()->whereIn('batch', $batches->pluck('batch'))->orderBy('id')->get()->groupBy('batch');

        return new SourcePage(
            array_map(fn (stdClass $batch): HealthRun => $this->run($batch, $results->get($batch->batch) ?? collect()), $batches->all()),
            total: $items::query()->distinct()->count('batch'),
        );
    }

    /** @param Collection<int, HealthCheckResultHistoryItem> $results */
    private function run(stdClass $batch, Collection $results): HealthRun
    {
        $problems = $results->filter(fn (HealthCheckResultHistoryItem $result): bool => RunStatus::of($result->status) !== RunStatus::Passed);

        return new HealthRun([
            'id' => (int) $batch->id,
            'finished_at' => $batch->ended_at,
            'status' => match (true) {
                $problems->isEmpty() => RunStatus::Passed,
                $problems->contains(fn (HealthCheckResultHistoryItem $result): bool => RunStatus::of($result->status) === RunStatus::Failed) => RunStatus::Failed,
                default => RunStatus::Warning,
            },
            'problems' => $problems->isEmpty() ? null : $problems->map(fn (HealthCheckResultHistoryItem $result): string => CheckWords::label($result->check_name, $result->check_label))->join(', '),
        ]);
    }
}
