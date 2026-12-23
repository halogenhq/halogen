<?php

declare(strict_types=1);

namespace Halogen\Runs;

use Halogen\Http\BulkOutcome;
use Illuminate\Bus\Batch;
use Illuminate\Support\Facades\Bus;
use Illuminate\Support\Facades\Cache;

/**
 * The queued runs that a program started, until it asks how each went.
 *
 * @internal
 *
 * @phpstan-import-type Outcomes from BulkOutcome
 *
 * @phpstan-type Started array{panel: string, tenant: string|null, user: string, slug: string, action: string, keys: list<string>}
 * @phpstan-type Ended array{isCancelled: bool, outcomes: Outcomes}
 */
final readonly class ProgramRuns
{
    /** @param list<string> $keys */
    public function keep(ActionRun $run, string $slug, string $action, array $keys): void
    {
        Cache::put(self::key($run->id), [
            'panel' => $run->origin->panel,
            'tenant' => $run->origin->tenant,
            'user' => (string) $run->origin->user,
            'slug' => $slug,
            'action' => $action,
            'keys' => $keys,
        ], ActionRun::LIFETIME);
    }

    public function follow(ActionRun $run, string $batch): void
    {
        if (Cache::has(self::key($run->id))) {
            Cache::put(self::key($run->id, 'batch'), $batch, ActionRun::LIFETIME);
        }
    }

    public function finish(ActionRun $run, BulkOutcome $outcome, bool $isCancelled): void
    {
        $started = $this->started($run->id);
        if ($started === null) {
            return;
        }
        $outcomes = $outcome->toArray();
        $silent = array_values(array_diff($started['keys'], array_column($outcomes['succeeded'], 'key'), array_column($outcomes['left'], 'key')));
        foreach ($outcomes['left'] as $at => $left) {
            if ($left['key'] === '') {
                $outcomes['left'][$at]['key'] = (string) array_shift($silent);
            }
        }
        Cache::put(self::key($run->id, 'end'), ['isCancelled' => $isCancelled, 'outcomes' => $outcomes], ActionRun::LIFETIME);
    }

    /** @return Started|null */
    public function started(string $id): ?array
    {
        /** @var Started|null */
        return Cache::get(self::key($id));
    }

    /** @return Ended|null Null while the queue has it. */
    public function ended(string $id): ?array
    {
        /** @var Ended|null */
        return Cache::get(self::key($id, 'end'));
    }

    /** In percent. */
    public function progress(string $id): int
    {
        $found = $this->batch($id);

        // All of its jobs ran, and the run isn't over before its outcome is there.
        return $found === null ? 0 : min(99, (int) floor(UserRuns::progress($found) * 100));
    }

    public function batch(string $id): ?Batch
    {
        $batch = Cache::get(self::key($id, 'batch'));

        return is_string($batch) ? Bus::findBatch($batch) : null;
    }

    private static function key(string $id, string $part = 'start'): string
    {
        return "halogen.program-run:{$id}:{$part}";
    }
}
