<?php

declare(strict_types=1);

namespace Halogen\Operations;

use Halogen\Eloquent\Columns;
use Halogen\Schema\Icon;
use Halogen\Table\SourcePage;
use Halogen\Table\SourceQuery;
use Halogen\Table\Table;
use Halogen\Table\TableSource;
use Halogen\Table\TextColumn;
use Illuminate\Contracts\Config\Repository as Config;
use Illuminate\Contracts\Console\Kernel;
use Illuminate\Support\Collection;
use Spatie\ScheduleMonitor\Models\MonitoredScheduledTask;
use Spatie\ScheduleMonitor\Support\ScheduledTasks\ScheduledTasks as Schedule;
use Spatie\ScheduleMonitor\Support\ScheduledTasks\Tasks\Task;

/**
 * The tasks that the schedule monitor follows, by name.
 *
 * @extends TableSource<ScheduledTask>
 */
final class ScheduledTasks extends TableSource
{
    protected string $model = ScheduledTask::class;

    public function __construct(private readonly Config $config, private readonly Kernel $artisan) {}

    public function table(Columns $task): Table
    {
        return Table::make([
            TextColumn::make($task->name)->label(__('Task'))->sortable(),
            TextColumn::make($task->health)->label(__('Health'))->badge(),
            TextColumn::make($task->expression)->label(__('Runs')),
            TextColumn::make($task->last_finished_at)->label(__('Last finished'))->since()->placeholder(__('Never')),
            TextColumn::make($task->next_due_at)->label(__('Next due'))->dateTime()->placeholder(__('Run schedule-monitor:sync')),
        ])
            ->emptyStateHeading(__('No tasks'))
            ->emptyStateDescription(__('The schedule monitor follows none.'))
            ->emptyStateIcon(Icon::CalendarClock)
            ->paginated([25, 50, 100]);
    }

    public function sortable(Columns $task): array
    {
        return [$task->name];
    }

    public function records(SourceQuery $query): SourcePage
    {
        $synced = $this->synced();

        return new SourcePage(...InMemory::page($synced->concat($this->notSynced($synced)), $query, []));
    }

    /** How many tasks failed or are late. */
    public function failing(): int
    {
        return $this->synced()->whereIn('health', [TaskHealth::Failed, TaskHealth::Late])->count();
    }

    /** @return Collection<int, ScheduledTask> */
    private function synced(): Collection
    {
        /** @var class-string<MonitoredScheduledTask> $tasks */
        $tasks = $this->config->string('schedule-monitor.models.monitored_scheduled_task');

        return $tasks::query()->get()->toBase()->map(ScheduledTask::monitored(...));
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
}
