<?php

declare(strict_types=1);

namespace Halogen\Operations;

use Halogen\Attributes\Navigation;
use Halogen\Attributes\Slug;
use Halogen\Eloquent\Column;
use Halogen\Eloquent\Columns;
use Halogen\Form\Form;
use Halogen\Resource;
use Halogen\Schema\Icon;
use Halogen\Table\DateFilter;
use Halogen\Table\SelectFilter;
use Halogen\Table\Table;
use Halogen\Table\TextColumn;
use Illuminate\Database\Eloquent\Builder;
use Illuminate\Database\Eloquent\Collection;
use SortDirection;

/**
 * The jobs, the panels' queued actions and the tasks that ended, under the plugin's `finishedJobs()`.
 *
 * @extends \Halogen\Resource<FinishedJob>
 */
#[Navigation(icon: Icon::ListChecks, sort: 3)]
#[Slug('finished-jobs')]
final class FinishedJobResource extends Resource
{
    use PlacedByPlugin;

    protected string $model = FinishedJob::class;

    public function modelLabel(): string
    {
        return __('finished job');
    }

    public function pluralModelLabel(): string
    {
        return __('finished jobs');
    }

    public function navigationLabel(): string
    {
        return __('Finished jobs');
    }

    public function recordTitle(Columns $job): Column
    {
        return $job->label;
    }

    /** A job's event names no tenant. */
    public function isScopedToTenant(): bool
    {
        return false;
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

    public function query(Builder $query): Builder
    {
        return $query->whereNotNull('finished_at');
    }

    public function form(Columns $job): Form
    {
        return Form::make([]);
    }

    /** A long history is slow to count, so the list reads from a cursor and has no total. */
    public function table(Columns $job): Table
    {
        return Table::make([
            TextColumn::make($job->label)->label(__('Name'))->searchable(),
            TextColumn::enum($job->outcome)->label(__('Outcome'))->badge(),
            TextColumn::make($job->finished_at)->label(__('Finished'))->since()->dateTooltip(),
            TextColumn::computed('took', fn (FinishedJob $job): ?string => $job->duration_ms === null ? null : Took::of($job->duration_ms))->label(__('Took')),
            TextColumn::loaded('started_by', /** @param Collection<int, FinishedJob> $jobs */ fn (Collection $jobs): array => app(Starters::class)->of($jobs))->label(__('Started by')),
            TextColumn::enum($job->kind)->label(__('Kind'))->toggleableHiddenByDefault(),
            TextColumn::make($job->queue)->label(__('Queue'))->searchable()->toggleableHiddenByDefault(),
            TextColumn::make($job->connection)->label(__('Connection'))->toggleableHiddenByDefault(),
            TextColumn::make($job->attempts)->label(__('Attempts'))->toggleableHiddenByDefault(),
        ])
            ->filters([
                SelectFilter::make($job->outcome)->label(__('Outcome'))->options(self::ends()),
                SelectFilter::enum($job->kind)->label(__('Kind')),
                SelectFilter::make($job->user_id)->label(__('Started by'))->optionsUsing(fn (): array => app(Starters::class)->all()),
                DateFilter::make($job->finished_at)->label(__('Finished')),
            ])
            ->recordUrlUsing($this->failure(...))
            ->defaultSort($job->id, SortDirection::Descending)
            ->searchPlaceholder(__('Search names and queues'))
            ->recordActions([])
            ->toolbarActions([])
            ->emptyStateHeading(__('No finished jobs'))
            ->emptyStateDescription(__('A job comes here as it ends.'))
            ->emptyStateIcon(Icon::ListChecks)
            ->cursorPaginate()
            ->paginated([25, 50, 100]);
    }

    /** The page of a job that failed, which has its error. */
    private function failure(FinishedJob $job): ?string
    {
        $isFailure = $job->kind === RunKind::Job && $job->outcome === RunOutcome::Failed;

        return $isFailure && $this->plugin->showsQueues && app(FailedJobs::class)->isKeyedByUuid()
            ? FailedJobResource::viewUrl(new FailedJob(['job_id' => $job->run_id]))
            : null;
    }

    /** @return array<string, string> */
    private static function ends(): array
    {
        $ends = [];
        foreach (RunOutcome::cases() as $outcome) {
            if ($outcome !== RunOutcome::Running) {
                $ends[$outcome->value] = $outcome->label();
            }
        }

        return $ends;
    }
}
