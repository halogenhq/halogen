<?php

declare(strict_types=1);

namespace Halogen\Operations;

use Halogen\Eloquent\Columns;
use Halogen\Stores\ChecksExistence;
use Halogen\Stores\FindsRecords;
use Halogen\Stores\RecordStore;
use Halogen\Table\SourcePage;
use Halogen\Table\SourceQuery;
use Illuminate\Contracts\Config\Repository as Config;
use Illuminate\Contracts\Console\Kernel;
use Illuminate\Support\Collection;
use Spatie\ScheduleMonitor\Models\MonitoredScheduledTask;
use Spatie\ScheduleMonitor\Models\MonitoredScheduledTaskLogItem;
use Spatie\ScheduleMonitor\Support\ScheduledTasks\ScheduledTasks as Schedule;
use Spatie\ScheduleMonitor\Support\ScheduledTasks\Tasks\Task;

/**
 * The tasks that the schedule monitor follows, by name.
 *
 * @extends RecordStore<ScheduledTask>
 *
 * @implements FindsRecords<ScheduledTask>
 */
final class ScheduledTasks extends RecordStore implements ChecksExistence, FindsRecords
{
    private const int SHOWN_RUNS = 25;

    protected string $model = ScheduledTask::class;

    public function __construct(private readonly Config $config, private readonly Kernel $artisan) {}

    public function sortable(Columns $task): array
    {
        return [$task->name];
    }

    public function records(SourceQuery $query): SourcePage
    {
        return new SourcePage(...InMemory::page($this->all(), $query, []));
    }

    public function find(string $key): ?ScheduledTask
    {
        $task = $this->all()->firstWhere('name', $key);

        return $task?->fill(['runs' => $this->newestRuns($key)]);
    }

    public function exists(string $key): bool
    {
        return $this->all()->contains('name', $key);
    }

    /** How many tasks failed or are late. */
    public function failing(): int
    {
        return $this->synced()->whereIn('health', [TaskHealth::Failed, TaskHealth::Late])->count();
    }

    /** @return Collection<int, ScheduledTask> */
    private function all(): Collection
    {
        $synced = $this->synced();

        return $synced->concat($this->notSynced($synced));
    }

    /** @return Collection<int, ScheduledTask> */
    private function synced(): Collection
    {
        return $this->monitored()::query()->get()->toBase()->map(ScheduledTask::monitored(...));
    }

    /**
     * @param  Collection<int, ScheduledTask>  $synced
     * @return Collection<int, ScheduledTask>
     */
    private function notSynced(Collection $synced): Collection
    {
        // Laravel loads the schedule with the console's commands.
        $this->artisan->all();
        $names = $synced->pluck('name')->flip();

        /** @var Collection<int, Task> $tasks */
        $tasks = Schedule::createForSchedule()->uniqueTasks();

        return $tasks->reject(fn (Task $task): bool => $names->has((string) $task->name()))
            ->map(fn (Task $task): ScheduledTask => ScheduledTask::notSynced((string) $task->name(), $task->cronExpression()))
            ->values();
    }

    /** @return list<ScheduledRun> */
    private function newestRuns(string $task): array
    {
        /** @var iterable<MonitoredScheduledTaskLogItem> $items */
        $items = $this->monitored()::query()->where('name', $task)->first()?->logItems()
            ->whereIn('type', [MonitoredScheduledTaskLogItem::TYPE_FINISHED, MonitoredScheduledTaskLogItem::TYPE_FAILED, MonitoredScheduledTaskLogItem::TYPE_SKIPPED])
            ->limit(2 * self::SHOWN_RUNS)
            ->get() ?? [];
        $runs = [];
        $reason = null;
        foreach ($items as $item) {
            $run = ScheduledRun::logged($item, $reason);
            // A command that fails is logged twice: with its exit code, and then with why.
            if ($reason !== null && $run->outcome === RunOutcome::Failed && $run->exit_code !== null) {
                array_pop($runs);
            }
            $runs[] = $run;
            $reason = $run->exit_code === null ? $run->error : null;
        }

        return array_slice($runs, 0, self::SHOWN_RUNS);
    }

    /** @return class-string<MonitoredScheduledTask> */
    private function monitored(): string
    {
        /** @var class-string<MonitoredScheduledTask> */
        return $this->config->string('schedule-monitor.models.monitored_scheduled_task');
    }
}
