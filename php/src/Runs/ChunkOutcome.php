<?php

declare(strict_types=1);

namespace Halogen\Runs;

use Halogen\Http\BulkOutcome;
use Illuminate\Support\Facades\Cache;

/**
 * What a job of a queued action did so far, which it writes before each record, so that a worker that dies leaves it.
 *
 * @internal
 *
 * @phpstan-import-type Outcomes from BulkOutcome
 *
 * @phpstan-type Kept array{outcomes: Outcomes|null, running: string|null, isTogether: bool, toast: array<string, mixed>|null, file: array<string, mixed>|null, isOver: bool, hasFailed: bool}
 */
final readonly class ChunkOutcome
{
    private function __construct(private string $key) {}

    public static function of(ActionRun $run, int $chunk): self
    {
        return new self("halogen.queued-run:{$run->id}:{$chunk}");
    }

    /** Whether no other try of the job has started. */
    public function start(bool $isTogether): bool
    {
        return Cache::add($this->key, $this->kept(isTogether: $isTogether), ActionRun::LIFETIME);
    }

    /** @param string $next The route key of the record that comes next. */
    public function advance(BulkOutcome $outcome, string $next): void
    {
        Cache::put($this->key, $this->kept($outcome, $next), ActionRun::LIFETIME);
    }

    /**
     * @param  array<string, mixed>|null  $toast  The action's own, or why it was refused.
     * @param  array<string, mixed>|null  $file  The action of the message that offers the file which the run made.
     */
    public function finish(?BulkOutcome $outcome, ?array $toast, ?array $file = null): void
    {
        Cache::put($this->key, $this->kept($outcome, toast: $toast, file: $file, isOver: true), ActionRun::LIFETIME);
    }

    /** The action failed, and the application's log says why. */
    public function fail(): void
    {
        Cache::put($this->key, $this->kept(isOver: true, hasFailed: true), ActionRun::LIFETIME);
    }

    public function forget(): void
    {
        Cache::forget($this->key);
    }

    /** @return Kept|null */
    public function read(): ?array
    {
        /** @var Kept|null */
        return Cache::get($this->key);
    }

    /**
     * @param  array<string, mixed>|null  $toast
     * @param  array<string, mixed>|null  $file
     * @return Kept
     */
    private function kept(?BulkOutcome $outcome = null, ?string $running = null, bool $isTogether = false, ?array $toast = null, ?array $file = null, bool $isOver = false, bool $hasFailed = false): array
    {
        return ['outcomes' => $outcome?->toArray(), 'running' => $running, 'isTogether' => $isTogether, 'toast' => $toast, 'file' => $file, 'isOver' => $isOver, 'hasFailed' => $hasFailed];
    }
}
