<?php

declare(strict_types=1);

namespace Halogen\Operations;

use Halogen\CurrentPanel;
use Halogen\Eloquent\Columns;
use Halogen\Stores\ChecksExistence;
use Halogen\Stores\FindsRecords;
use Halogen\Stores\RecordStore;
use Halogen\Table\SourcePage;
use Halogen\Table\SourceQuery;
use Halogen\Tenancy\CurrentTenant;

/**
 * The tasks that the plugin's `tasks()` and `queuingTasks()` name, each with its runs under the current tenant.
 *
 * @extends RecordStore<Task>
 *
 * @implements FindsRecords<Task>
 */
final class Tasks extends RecordStore implements ChecksExistence, FindsRecords
{
    private const int SHOWN_RUNS = 25;

    protected string $model = Task::class;

    public function __construct(private readonly Operations $plugin, private readonly CurrentTenant $tenant, private readonly Starters $starters) {}

    /** In the application's order, whatever the sort. */
    public function records(SourceQuery $query): SourcePage
    {
        $tasks = $this->plugin->allTasks();

        return new SourcePage(
            array_map(fn (string $action): Task => $this->withRuns(Task::of($action), 1), array_slice($tasks, $query->offset(), $query->perPage)),
            count($tasks),
        );
    }

    public function sortable(Columns $task): array
    {
        return [$task->name];
    }

    public function find(string $key): ?Task
    {
        $task = $this->named($key);

        return $task === null ? null : $this->withRuns($task, self::SHOWN_RUNS);
    }

    public function exists(string $key): bool
    {
        return $this->named($key) !== null;
    }

    private function named(string $name): ?Task
    {
        return array_find(array_map(Task::of(...), $this->plugin->allTasks()), fn (Task $task): bool => $task->name === $name);
    }

    private function withRuns(Task $task, int $count): Task
    {
        $tenant = $this->tenant->get()?->getKey();
        $found = FinishedJob::query()
            ->where('kind', RunKind::Task)
            ->where('name', $task->name)
            ->where('panel', CurrentPanel::id())
            ->where('tenant', is_scalar($tenant) ? (string) $tenant : null)
            ->orderByDesc('id')
            ->limit($count)
            ->get();
        $starters = $this->starters->of($found);
        $runs = array_values($found->map(fn (FinishedJob $run): TaskRun => new TaskRun(
            self::shown($run),
            $run->started_at ?? $run->finished_at,
            $run->duration_ms === null ? null : Took::of($run->duration_ms),
            $starters[$run->id] ?? null,
        ))->all());
        $last = $runs[0] ?? null;

        return $task->fill([
            'outcome' => $last?->outcome,
            'last_run_at' => $last?->started_at,
            'started_by' => $last?->started_by,
            'runs' => $runs,
        ]);
    }

    /** A run without an end after a day lost its worker, and `halogen:prune` hasn't ended it. */
    private static function shown(FinishedJob $run): RunOutcome
    {
        return $run->finished_at === null && $run->started_at?->isBefore(now()->subDay()) ? RunOutcome::Failed : $run->outcome;
    }
}
