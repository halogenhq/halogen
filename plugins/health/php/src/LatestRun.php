<?php

declare(strict_types=1);

namespace Halogen\Health;

use Illuminate\Support\Collection;
use Spatie\Health\Health;
use Spatie\Health\ResultStores\StoredCheckResults\StoredCheckResult;

/** The last results of the first store that the application configures. */
final readonly class LatestRun
{
    /** @param Collection<int, StoredCheckResult>|null $checks None before the first run. */
    private function __construct(public ?Collection $checks) {}

    public static function get(): self
    {
        return new self(app(Health::class)->resultStores()->first()?->latestResults()?->storedCheckResults);
    }

    /** @return Collection<int, StoredCheckResult> */
    public function problems(): Collection
    {
        return collect($this->checks)->filter(fn (StoredCheckResult $check): bool => RunStatus::of($check->status) !== RunStatus::Passed)->values();
    }
}
