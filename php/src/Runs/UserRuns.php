<?php

declare(strict_types=1);

namespace Halogen\Runs;

use Closure;
use Halogen\Imports\ImportReceipts;
use Halogen\PanelDefinition;
use Halogen\Schema\Absent;
use Halogen\Schema\QueuedRun;
use Halogen\Support\StoredName;
use Halogen\Tenancy\CurrentTenant;
use Illuminate\Bus\Batch;
use Illuminate\Support\Facades\Auth;
use Illuminate\Support\Facades\Bus;
use Illuminate\Support\Facades\Cache;

/**
 * The queued runs that the user started in the panel and the tenant, which nobody else sees or cancels.
 *
 * @internal
 *
 * @phpstan-type Followed array{id: string, batch: string, label: string, records: int, retryUrl: string|null}
 */
final readonly class UserRuns
{
    // A change waits as long for the lock as it holds it at most.
    private const int LOCK = 5;

    public function __construct(private PanelDefinition $panel, private CurrentTenant $tenant, private ImportReceipts $receipts) {}

    /** @param string|null $retryUrl What resumes an import once it stopped. No other run has one. */
    public function follow(string $id, string $batch, string $label, int $records, ?string $retryUrl = null): void
    {
        $this->change(fn (array $runs): array => [
            // An import that the user tries again before a page showed that it stopped.
            ...array_values(array_filter($runs, fn (array $run): bool => $run['id'] !== $id)),
            ['id' => $id, 'batch' => $batch, 'label' => $label, 'records' => $records, 'retryUrl' => $retryUrl],
        ]);
    }

    /** @return list<QueuedRun> One that ended is among them once. */
    public function shown(): array
    {
        if (Cache::missing($this->key())) {
            return [];
        }
        $shown = [];
        $this->change(function (array $runs) use (&$shown): array {
            $going = [];
            foreach ($runs as $run) {
                $batch = Bus::findBatch($run['batch']);
                if ($batch === null) {
                    continue;
                }
                $state = $this->state($run, $batch);
                $shown[] = $state;
                if (! $state->isFinished && ! $state->isCancelled) {
                    $going[] = $run;
                }
            }

            return $going;
        });

        return $shown;
    }

    /** Stops the jobs that wait. The records that ran stay as they are. */
    public function cancel(string $id): bool
    {
        $run = array_find($this->followed(), fn (array $run): bool => $run['id'] === $id);
        if ($run === null) {
            return false;
        }
        $batch = Bus::findBatch($run['batch']);
        if ($batch !== null && ! self::isOver($batch)) {
            $batch->cancel();
        }

        return true;
    }

    /** @param Followed $run */
    private function state(array $run, Batch $batch): QueuedRun
    {
        $isImport = $run['retryUrl'] !== null;
        $isOver = self::isOver($batch);
        // The first job of an import that fails cancels its batch, whose other jobs then end without a write.
        $hasFailed = $isImport && $batch->hasFailures();
        $isCancelled = $batch->cancelled() && ($isOver || ! $hasFailed);
        $ran = $isImport && ! $isOver ? $this->receipts->count($run['id']) / max(1, $run['records']) : self::progress($batch);

        $tenant = $this->tenant->get();

        return new QueuedRun(
            route("halogen.{$this->panel->id}.queued-runs.destroy", [...($tenant === null ? [] : ['tenant' => $this->panel->tenancy->keyOf($tenant)]), 'run' => $run['id']], absolute: false),
            $run['id'],
            $isCancelled,
            $isOver && ! $isCancelled,
            $run['label'],
            (int) min(100, floor($ran * 100)),
            $run['records'],
            $hasFailed && $isOver ? $run['retryUrl'] : Absent::Property,
        );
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
    private function followed(): array
    {
        /** @var list<Followed> */
        return Cache::get($this->key(), []);
    }

    /**
     * The lock keeps the runs that two tabs start at once.
     *
     * @param  Closure(list<Followed>): list<Followed>  $change
     */
    private function change(Closure $change): void
    {
        $key = $this->key();
        Cache::lock("{$key}:lock", self::LOCK)->block(self::LOCK, function () use ($key, $change): void {
            $runs = $change($this->followed());
            $runs === [] ? Cache::forget($key) : Cache::put($key, $runs, ActionRun::LIFETIME);
        });
    }

    private function key(): string
    {
        $tenant = $this->tenant->get();

        return StoredName::key('halogen.queued-runs', $this->panel->id, $tenant === null ? '' : $this->panel->tenancy->keyOf($tenant), (string) Auth::id());
    }
}
