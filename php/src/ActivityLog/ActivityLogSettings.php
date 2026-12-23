<?php

declare(strict_types=1);

namespace Halogen\ActivityLog;

/** @internal */
final readonly class ActivityLogSettings
{
    /**
     * @param  class-string<ActivityLogEntry>  $model
     * @param  string|null  $ability  What opens the Activity page, which a panel without one lacks.
     * @param  int|null  $retention  In days. Null keeps every entry.
     */
    public function __construct(public string $model, public ?string $ability, public ?int $retention) {}
}
