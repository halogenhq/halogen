<?php

declare(strict_types=1);

namespace Halogen\Runs;

use Closure;
use Halogen\Broadcasting\RunProgress;
use Halogen\Http\UserNotifications;
use Halogen\Icons\IconDrawings;
use Halogen\Imports\ImportReceipts;
use Halogen\PanelDefinition;
use Halogen\Schema\Absent;
use Halogen\Schema\QueuedRun;
use Halogen\Support\StoredName;
use Halogen\Tenancy\CurrentTenant;
use Halogen\Transfers\Origin;
use Illuminate\Bus\Batch;
use Illuminate\Support\Facades\Auth;
use Illuminate\Support\Facades\Bus;
use Illuminate\Support\Facades\Cache;

/**
 * What the user runs in the background in the panel and the tenant, which nobody else sees or cancels.
 *
 * @internal
 *
 * @phpstan-type Followed array{id: string, kind: string, label: string, records: int, startedAt: int, batch: string|null, overAt: int|null, notification: array<string, mixed>|null, isCancelled?: bool, progress?: int|null, isWaiting?: bool, queue?: string|null}
 */
final readonly class UserRuns
{
    // A change waits as long for the lock as it holds it at most.
    private const int LOCK = 5;

    // How long a run that ended stays, for every page that the user has open to ask for it.
    private const int SHOWN = 60;

    // How long a run waits for the job that says how it went.
    private const int UNTOLD = 300;

    public function __construct(private PanelDefinition $panel, private CurrentTenant $tenant, private ImportReceipts $receipts, private RunProgress $progress) {}

    /**
     * Before the queue has it, as the `sync` connection runs it at once. `batched()` tells its batch.
     *
     * @param  string|null  $queue  The one that the run names, or null for the connection's default.
     */
    public function follow(Origin $at, RunKind $kind, string $id, string $label, int $records = 0, ?string $queue = null): void
    {
        Cache::forget(self::toldKey($id));
        self::change(self::keyOf($at), fn (array $runs): array => [
            // An import that the user tries again keeps its ID.
            ...self::without($runs, $id),
            ['id' => $id, 'kind' => $kind->value, 'label' => $label, 'records' => $records, 'startedAt' => now()->getTimestamp(), 'batch' => null, 'overAt' => null, 'notification' => null, 'isWaiting' => true, 'queue' => $queue],
        ]);
    }

    public function batched(Origin $at, string $id, string $batch): void
    {
        self::change(self::keyOf($at), fn (array $runs): array => array_map(fn (array $run): array => $run['id'] === $id ? [...$run, 'batch' => $batch] : $run, $runs));
    }

    /** Tells the pages that the run's first job began. Each later job of it finds that it has. */
    public function begin(Origin $at, string $id): void
    {
        $key = self::keyOf($at);
        rescue(function () use ($at, $id, $key): void {
            if (array_any(self::followed($key), fn (array $run): bool => $run['id'] === $id && self::isWaiting($run))) {
                self::change($key, fn (array $runs): array => array_map(fn (array $run): array => $run['id'] === $id ? [...$run, 'isWaiting' => false] : $run, $runs));
                $this->progress->tell($at, $id);
            }
        });
    }

    public function forget(Origin $at, string $id): void
    {
        self::change(self::keyOf($at), fn (array $runs): array => self::without($runs, $id));
    }

    /**
     * The bell has the notification by now, and a job that fails past it would tell the user again.
     *
     * @param  array<string, mixed>  $notification  How it went, as the bell says it.
     */
    public function end(Origin $at, string $id, array $notification): void
    {
        rescue(fn (): bool => Cache::put(self::toldKey($id), true, ActionRun::LIFETIME));
        rescue(fn () => $this->show($at, $id, $notification));
    }

    /** Whether the user knows how the run went, so that a job which the queue hands out again does nothing. */
    public function isTold(string $id): bool
    {
        return Cache::has(self::toldKey($id));
    }

    /** @param array<string, mixed> $notification */
    private function show(Origin $at, string $id, array $notification): void
    {
        // A page that lacks one of its icons draws it with these.
        $drawings = json_decode((string) json_encode(IconDrawings::in(UserNotifications::icons($notification)), JSON_THROW_ON_ERROR), true);
        $over = ['overAt' => now()->getTimestamp(), 'notification' => [...$notification, ...($drawings === null ? [] : ['iconNodes' => $drawings])]];
        // It keeps what its batch says at the end, so that a page asks for no batch of a run that is over.
        self::change(self::keyOf($at), fn (array $runs): array => array_map(fn (array $run): array => $run['id'] === $id ? [...$run, ...$over, ...$this->reached($run, self::batch($run), isOver: true)] : $run, $runs));
        $this->progress->tell($at, $id);
    }

    /** @return list<array<mixed>> Each a `QueuedRun`, with its notification as the bell keeps it. */
    public function shown(): array
    {
        $key = $this->key();
        $runs = self::followed($key);
        $now = now()->getTimestamp();
        $shown = $over = $gone = [];
        foreach ($runs as $run) {
            $batch = $run['notification'] === null ? self::batch($run) : null;
            $isOver = $run['notification'] !== null || $batch !== null && self::isOver($batch);
            $since = $run['overAt'] ?? ($isOver ? $now : null);
            $isGone = match (true) {
                $run['notification'] !== null => $now - $since >= self::SHOWN,
                $isOver => $now - $since >= self::UNTOLD,
                default => $batch === null && ($run['batch'] !== null || $now - $run['startedAt'] >= self::UNTOLD),
            };
            if ($isGone) {
                $gone[] = $run['id'];

                continue;
            }
            if ($since !== $run['overAt']) {
                $over[] = $run['id'];
            }
            $shown[] = $this->state($run, $batch, $isOver);
        }
        if ($gone !== [] || $over !== []) {
            // Another page may have started one meanwhile, or an import that the user tries again.
            $seen = array_column($runs, 'startedAt', 'id');
            self::change($key, fn (array $runs): array => array_values(array_map(
                fn (array $run): array => in_array($run['id'], $over, true) ? [...$run, 'overAt' => $run['overAt'] ?? $now] : $run,
                array_filter($runs, fn (array $run): bool => ! in_array($run['id'], $gone, true) || $seen[$run['id']] !== $run['startedAt']),
            )));
        }

        return $shown;
    }

    /** Stops the jobs that wait. The records that ran stay as they are. */
    public function cancel(string $id): bool
    {
        $run = array_find(self::followed($this->key()), fn (array $run): bool => $run['id'] === $id);
        if ($run === null || $run['kind'] === RunKind::Export->value) {
            return false;
        }
        $batch = self::batch($run);
        if ($batch !== null && ! self::isOver($batch)) {
            $batch->cancel();
        }

        return true;
    }

    /**
     * @param  Followed  $run
     * @return array<mixed>
     */
    private function state(array $run, ?Batch $batch, bool $isOver): array
    {
        ['isCancelled' => $isCancelled, 'progress' => $progress] = $run['notification'] === null
            ? $this->reached($run, $batch, $isOver)
            : ['isCancelled' => $run['isCancelled'] ?? false, 'progress' => $run['progress'] ?? null];
        $tenant = $this->tenant->get();
        $isWaiting = self::isWaiting($run);

        $state = new QueuedRun(
            $run['id'],
            $isCancelled,
            $isWaiting,
            $run['label'],
            $run['records'],
            $isOver || $isCancelled || $run['kind'] === RunKind::Export->value
                ? Absent::Property
                : route("halogen.{$this->panel->id}.queued-runs.destroy", [...($tenant === null ? [] : ['tenant' => $this->panel->tenancy->keyOf($tenant)]), 'run' => $run['id']], absolute: false),
            progress: $isWaiting ? Absent::Property : $progress ?? Absent::Property,
            workerCommand: $isWaiting && config()->boolean('app.debug') ? self::workerCommand($run) : Absent::Property,
        );

        return [...(array) $state->jsonSerialize(), ...($run['notification'] === null ? [] : ['notification' => $run['notification']])];
    }

    /**
     * @param  Followed  $run
     * @return array{isCancelled: bool, progress: int|null}
     */
    private function reached(array $run, ?Batch $batch, bool $isOver): array
    {
        $kind = RunKind::from($run['kind']);
        $part = match (true) {
            $kind === RunKind::Import => $isOver ? 1 : $this->receipts->count($run['id']) / max(1, $run['records']),
            $kind === RunKind::Action && $batch !== null && $batch->totalJobs > 1 => self::progress($batch),
            default => null,
        };

        return [
            // The first job of a transfer that fails cancels its batch, whose other jobs then end without a write.
            'isCancelled' => $batch !== null && $batch->cancelled() && ($kind === RunKind::Action || ! $batch->hasFailures()),
            'progress' => $part === null ? null : (int) min(100, floor($part * 100)),
        ];
    }

    /** @param Followed $run */
    private static function isWaiting(array $run): bool
    {
        return $run['notification'] === null && ($run['isWaiting'] ?? false);
    }

    /**
     * Of a worker that takes the run.
     *
     * @param  Followed  $run
     */
    private static function workerCommand(array $run): string
    {
        return 'php artisan queue:work'.(isset($run['queue']) ? " --queue={$run['queue']}" : '');
    }

    /** @param Followed $run */
    private static function batch(array $run): ?Batch
    {
        return $run['batch'] === null ? null : Bus::findBatch($run['batch']);
    }

    /** Whether each job has run. Laravel marks a batch as finished only where none of them failed. */
    public static function isOver(Batch $batch): bool
    {
        return $batch->pendingJobs <= $batch->failedJobs;
    }

    /** The part of the jobs that ran. */
    public static function progress(Batch $batch): float|int
    {
        return ($batch->totalJobs - $batch->pendingJobs + $batch->failedJobs) / max(1, $batch->totalJobs);
    }

    /** @return list<Followed> */
    private static function followed(string $key): array
    {
        /** @var list<Followed> */
        return Cache::get($key, []);
    }

    /**
     * @param  list<Followed>  $runs
     * @return list<Followed>
     */
    private static function without(array $runs, string $id): array
    {
        return array_values(array_filter($runs, fn (array $run): bool => $run['id'] !== $id));
    }

    /**
     * The lock keeps the runs that two tabs start at once.
     *
     * @param  Closure(list<Followed>): list<Followed>  $change
     */
    private static function change(string $key, Closure $change): void
    {
        Cache::lock("{$key}:lock", self::LOCK)->block(self::LOCK, function () use ($key, $change): void {
            $runs = $change(self::followed($key));
            $runs === [] ? Cache::forget($key) : Cache::put($key, $runs, ActionRun::LIFETIME);
        });
    }

    private static function toldKey(string $id): string
    {
        return "halogen.queued-runs:{$id}:told";
    }

    private function key(): string
    {
        $tenant = $this->tenant->get();

        return self::named($this->panel->id, $tenant === null ? null : $this->panel->tenancy->keyOf($tenant), Auth::id());
    }

    private static function keyOf(Origin $at): string
    {
        return self::named($at->panel, $at->tenant, $at->user);
    }

    private static function named(string $panel, ?string $tenant, int|string|null $user): string
    {
        return StoredName::key('halogen.queued-runs', $panel, $tenant ?? '', (string) $user);
    }
}
