<?php

declare(strict_types=1);

namespace Halogen\ActivityLog;

/** @internal */
final readonly class ActivityLogSettings
{
    /**
     * @param  class-string<ActivityLogEntry>  $model
     * @param  string|null  $ability  What opens the Activity page, which a panel without one lacks.
     * @param  string|null  $exportAbility  What lets its users export the page, which nobody does on a panel without one.
     * @param  int|null  $retention  In days. Null keeps every entry.
     */
    public function __construct(public string $model, public ?string $ability, public ?string $exportAbility, public ?int $retention) {}
}
