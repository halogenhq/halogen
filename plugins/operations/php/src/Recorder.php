<?php

declare(strict_types=1);

namespace Halogen\Operations;

use Halogen\Events\QueuedActionEnd;
use Halogen\Events\QueuedActionEnded;
use Halogen\Events\QueuedActionStarted;
use Halogen\PanelInfo;
use Illuminate\Contracts\Queue\Job;
use Illuminate\Queue\Events\JobAttempted;
use Illuminate\Queue\Events\JobFailed;
use Illuminate\Queue\Jobs\SyncJob;
use Illuminate\Support\Str;

/**
 * Keeps a row for each job that ends, each queued action and each run of a task, as the plugin of each panel asks. An error
 * is reported and dropped, since a job that ran doesn't fail for the row that it lacks.
 */
final class Recorder
{
    /** @var array<string, Operations> By the panel's ID, as the two below. */
    private array $plugins = [];

    /** @var array<string, string> */
    private array $guards = [];

    public function serves(PanelInfo $panel, Operations $plugin): void
    {
        $this->plugins[$panel->id] = $plugin;
        $this->guards[$panel->id] = $panel->guard;
    }

    /** The name of the provider of a panel's users. */
    public function usersOf(?string $panel): ?string
    {
        $guard = $this->guards[$panel ?? ''] ?? null;

        return $guard === null ? null : config()->string("auth.guards.{$guard}.provider");
    }

    /** A worker that stops at a job's timeout tells this alone, and for the others it tells `JobAttempted` after it. */
    public function jobFailed(JobFailed $event): void
    {
        $this->keepJob($event->job, $event->connectionName, RunOutcome::Failed, null);
    }

    public function jobAttempted(JobAttempted $event): void
    {
        $outcome = match (true) {
            $event->job->hasFailed() => RunOutcome::Failed,
            // The job runs again, and ends then.
            $event->job->isReleased() || $event->exception !== null => null,
            default => RunOutcome::Succeeded,
        };
        if ($outcome !== null) {
            $this->keepJob($event->job, $event->connectionName, $outcome, $event->duration);
        }
    }

    public function actionStarted(QueuedActionStarted $event): void
    {
        $kind = self::kindOf($event);
        if ($this->keeps($kind)) {
            rescue(fn () => FinishedJob::query()->insertOrIgnore(self::row([
                ...self::ofAction($event, $kind),
                'outcome' => RunOutcome::Running,
                'started_at' => now(),
            ])));
        }
    }

    public function actionEnded(QueuedActionEnded $event): void
    {
        $kind = self::kindOf($event);
        if (! $this->keeps($kind)) {
            return;
        }
        $outcome = match ($event->end) {
            QueuedActionEnd::Finished => $kind === RunKind::Task && $this->queues($event) ? RunOutcome::Queued : RunOutcome::Succeeded,
            QueuedActionEnd::Failed => RunOutcome::Failed,
            QueuedActionEnd::Cancelled => RunOutcome::Cancelled,
        };
        rescue(function () use ($event, $kind, $outcome): void {
            $run = FinishedJob::query()->where('run_id', $event->run)->first();
            if ($run === null) {
                // A run that was cancelled before a worker took it never started.
                FinishedJob::query()->insertOrIgnore(self::row([...self::ofAction($event, $kind), 'outcome' => $outcome, 'finished_at' => now()]));

                return;
            }
            $run->update([
                'outcome' => $outcome,
                'duration_ms' => $run->started_at === null ? null : (int) $run->started_at->diffInMilliseconds(now(), true),
                'finished_at' => now(),
            ]);
        });
    }

    /** Ends the runs whose worker died, and deletes the rows past their time: a task's runs after a year. */
    public function prune(): int
    {
        FinishedJob::query()->whereNull('finished_at')->where('started_at', '<', now()->subDay())
            ->update(['outcome' => RunOutcome::Failed, 'finished_at' => now()]);
        $keeping = array_filter($this->plugins, fn (Operations $plugin): bool => $plugin->keepsFinishedJobs);
        // Two panels share the table, so the shorter period holds.
        $days = min(array_map(fn (Operations $plugin): int => $plugin->retentionDays, $keeping) ?: [Operations::RETENTION_DAYS]);
        $jobs = FinishedJob::query()->where('kind', '<>', RunKind::Task)->where('finished_at', '<', now()->subDays($days))->delete();
        $tasks = FinishedJob::query()->where('kind', RunKind::Task)->where('finished_at', '<', now()->subYear())->delete();

        return $jobs + $tasks;
    }

    private function keepJob(Job $job, string $connection, RunOutcome $outcome, int|float|null $milliseconds): void
    {
        // The `sync` connection keeps no jobs: it runs each where it is dispatched, which a job of a worker may do too.
        if ($job instanceof SyncJob || ! $this->keepsJob($job->resolveName())) {
            return;
        }
        rescue(function () use ($job, $connection, $outcome, $milliseconds): void {
            $id = $job->uuid() ?? (string) $job->getJobId();
            $row = self::row([
                'run_id' => $id,
                'kind' => RunKind::Job,
                'name' => self::short($job->resolveName()),
                'label' => self::short($job->resolveName()),
                'connection' => self::short($connection),
                'queue' => self::short($job->getQueue()),
                'attempts' => $job->attempts(),
                'outcome' => $outcome,
                'duration_ms' => $milliseconds === null ? null : (int) round($milliseconds),
                'finished_at' => now(),
            ]);
            if (FinishedJob::query()->insertOrIgnore($row) === 0) {
                // A job whose failure came first, or one that was retried: its last end is the newest row.
                FinishedJob::query()->where('run_id', $id)->delete();
                FinishedJob::query()->insert($row);
            }
        });
    }

    private function keepsJob(string $name): bool
    {
        // The jobs of a queued action, which has one row, by its events.
        return $this->keeps(RunKind::Job) && ! str_starts_with($name, 'Halogen\\Runs\\')
            && ! array_any($this->plugins, fn (Operations $plugin): bool => in_array($name, $plugin->leftOut, true));
    }

    private function keeps(RunKind $kind): bool
    {
        return $kind === RunKind::Task || array_any($this->plugins, fn (Operations $plugin): bool => $plugin->keepsFinishedJobs);
    }

    /** Whether the task ends before the work that it puts on a queue. */
    private function queues(QueuedActionEnded $event): bool
    {
        return array_any($this->plugins[$event->panel]->queuingTasks ?? [], fn (string $action): bool => Task::of($action)->name === $event->action);
    }

    private static function kindOf(QueuedActionStarted|QueuedActionEnded $event): RunKind
    {
        return $event->resource === TaskResource::class ? RunKind::Task : RunKind::Action;
    }

    /** @return array<string, mixed> */
    private static function ofAction(QueuedActionStarted|QueuedActionEnded $event, RunKind $kind): array
    {
        return [
            'run_id' => $event->run,
            'kind' => $kind,
            'name' => self::short($event->action),
            'label' => self::short($event->label),
            'panel' => $event->panel,
            'tenant' => $event->tenant === null ? null : (string) $event->tenant,
            'user_id' => (string) $event->actor,
        ];
    }

    /**
     * The values as the model's casts store them.
     *
     * @param  array<string, mixed>  $values
     * @return array<string, mixed>
     */
    private static function row(array $values): array
    {
        return (new FinishedJob($values))->getAttributes();
    }

    /** What a string column holds on every database. */
    private static function short(string $text): string
    {
        return Str::substr($text, 0, 255);
    }
}
