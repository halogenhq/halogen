<?php

declare(strict_types=1);

namespace Halogen\Operations;

use Halogen\Cluster;
use Halogen\Panel;
use Halogen\Plugin;
use LogicException;
use Spatie\ScheduleMonitor\ScheduleMonitorServiceProvider;

/**
 * Shows what the application does outside its requests: its queues, the jobs that failed for good, the batches and the
 * scheduled tasks. The application's gate says who sees them, as `viewOperations`, and who changes them, as
 * `manageOperations`.
 */
final class Operations implements Plugin
{
    /** @var class-string<Cluster>|null */
    public private(set) ?string $cluster = null;

    public private(set) ?string $navigationGroup = null;

    /** @var list<string> */
    public private(set) array $queues = [];

    private bool $isBesideHorizon = false;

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
        $this->isBesideHorizon = true;

        return $this;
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
        if ($this->isBesideHorizon && ! $this->hasSchedule) {
            throw new LogicException('horizon() leaves the plugin the Schedule page alone: call scheduleMonitor() too.');
        }
        if (! $this->isBesideHorizon) {
            $panel->pages([QueuesPage::class])->resources([FailedJobResource::class, BatchResource::class]);
        }
        if ($this->hasSchedule) {
            $panel->pages([SchedulePage::class]);
        }
    }
}
