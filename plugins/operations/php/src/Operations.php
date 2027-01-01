<?php

declare(strict_types=1);

namespace Halogen\Operations;

use Halogen\Action\Action;
use Halogen\Cluster;
use Halogen\Panel;
use Halogen\PanelInfo;
use Halogen\Plugin;
use InvalidArgumentException;
use LogicException;
use Spatie\ScheduleMonitor\ScheduleMonitorServiceProvider;

/**
 * Shows what the application does outside its requests: its queues, the jobs that failed for good or finished, the batches,
 * the scheduled tasks and those that the staff starts. The application's gate says who sees them, as `viewOperations`, and
 * who changes them, as `manageOperations`.
 */
final class Operations implements Plugin
{
    /** How long the finished jobs stay, unless set. */
    public const int RETENTION_DAYS = 7;

    /** @var class-string<Cluster>|null */
    public private(set) ?string $cluster = null;

    public private(set) ?string $navigationGroup = null;

    /** @var list<string> */
    public private(set) array $queues = [];

    /** Whether the plugin has the queues, the failed jobs and the batches, which Horizon shows otherwise. */
    public private(set) bool $showsQueues = true;

    public private(set) bool $keepsFinishedJobs = false;

    public private(set) int $retentionDays = self::RETENTION_DAYS;

    /** @var list<string> The names of the jobs that the finished ones leave out. */
    public private(set) array $leftOut = [];

    /** @var list<class-string<Action<Task, *>>> */
    public private(set) array $tasks = [];

    /** @var list<class-string<Action<Task, *>>> Those that end before the work that they put on a queue. */
    public private(set) array $queuingTasks = [];

    private bool $hasSchedule = false;

    public static function make(): self
    {
        return new self;
    }

    /** @param class-string<Cluster> $cluster Holds the pages. */
    public function cluster(string $cluster): self
    {
        $this->cluster = $cluster;

        return $this;
    }

    /** Files the pages in another group of the sidebar than Operations. */
    public function navigationGroup(string $label): self
    {
        $this->navigationGroup = $label;

        return $this;
    }

    /**
     * Counts the jobs of these queues too, beside the default connection's own.
     *
     * @param  list<string>  $queues  Each as `queue:monitor` names it, such as `redis:mail`.
     */
    public function queues(array $queues): self
    {
        $this->queues = [...$this->queues, ...$queues];

        return $this;
    }

    /** Leaves the queues, the failed jobs and the batches to Horizon's dashboard, which shows them. */
    public function horizon(): self
    {
        $this->showsQueues = false;

        return $this;
    }

    /**
     * Keeps a row for each job that ends on a worker and each action that the panels queue, and lists them on a Finished jobs
     * page. A queue of many small jobs writes as many rows, which `withoutFinishedJobs()` leaves out by name.
     */
    public function finishedJobs(): self
    {
        $this->keepsFinishedJobs = true;

        return $this;
    }

    /** Keeps the finished jobs for so long. `halogen:prune` deletes the older ones. Where two panels set it, the shorter time holds. */
    public function finishedJobsRetention(int $days): self
    {
        $this->retentionDays = $days > 0 ? $days : throw new InvalidArgumentException('A finished job is kept for a day at least.');

        return $this;
    }

    /**
     * Keeps no row for these jobs.
     *
     * @param  list<string>  $jobs  Each by its class, or by what its `displayName()` returns.
     */
    public function withoutFinishedJobs(array $jobs): self
    {
        $this->leftOut = [...$this->leftOut, ...$jobs];

        return $this;
    }

    /**
     * Lists the work that the staff starts on a Tasks page, each a queued action of the application's on a `Task`.
     *
     * @param  list<class-string<Action<Task, *>>>  $actions
     */
    public function tasks(array $actions): self
    {
        $this->tasks = [...$this->tasks, ...$actions];

        return $this;
    }

    /**
     * Lists more tasks, whose actions put the work on a queue and end before it. Their runs read Queued in place of Succeeded.
     *
     * @param  list<class-string<Action<Task, *>>>  $actions
     */
    public function queuingTasks(array $actions): self
    {
        $this->queuingTasks = [...$this->queuingTasks, ...$actions];

        return $this;
    }

    /** @return list<class-string<Action<Task, *>>> */
    public function allTasks(): array
    {
        return [...$this->tasks, ...$this->queuingTasks];
    }

    /** Adds the Schedule page, over spatie/laravel-schedule-monitor. */
    public function scheduleMonitor(): self
    {
        if (! class_exists(ScheduleMonitorServiceProvider::class)) {
            throw new LogicException('scheduleMonitor() reads the runs that spatie/laravel-schedule-monitor records: run `composer require spatie/laravel-schedule-monitor`.');
        }
        $this->hasSchedule = true;

        return $this;
    }

    public function id(): string
    {
        return 'operations';
    }

    public function schema(): int
    {
        return 1;
    }

    public function register(Panel $panel): void
    {
        $resources = [
            ...($this->showsQueues ? [FailedJobResource::class] : []),
            ...($this->keepsFinishedJobs ? [FinishedJobResource::class] : []),
            ...($this->showsQueues ? [BatchResource::class] : []),
            ...($this->hasSchedule ? [ScheduledTaskResource::class] : []),
            ...($this->allTasks() === [] ? [] : [TaskResource::class]),
        ];
        if ($resources === []) {
            throw new LogicException('horizon() leaves the plugin no page: call scheduleMonitor(), finishedJobs() or tasks() too.');
        }
        $panel->pages($this->showsQueues ? [QueuesPage::class] : [])
            ->resources($resources)
            ->onPrune('finished jobs', fn (): int => app(Recorder::class)->prune())
            ->onBoot(fn (PanelInfo $info) => app(Recorder::class)->serves($info, $this));
    }
}
