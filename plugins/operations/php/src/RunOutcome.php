<?php

declare(strict_types=1);

namespace Halogen\Operations;

use Halogen\HasColor;
use Halogen\HasLabel;
use Halogen\Schema\Color;

/** How a job, an action or a task ended. */
enum RunOutcome: string implements HasColor, HasLabel
{
    /** A task or an action that hasn't ended. */
    case Running = 'running';
    case Succeeded = 'succeeded';
    /** A task that put its work on a queue, as the plugin's `queuingTasks()` names it. */
    case Queued = 'queued';
    case Failed = 'failed';
    case Cancelled = 'cancelled';
    /** A scheduled task that was due and had a reason not to run. */
    case Skipped = 'skipped';

    public function label(): string
    {
        return match ($this) {
            self::Running => __('Running'),
            self::Succeeded => __('Succeeded'),
            self::Queued => __('Queued'),
            self::Failed => __('Failed'),
            self::Cancelled => __('Cancelled'),
            self::Skipped => __('Skipped'),
        };
    }

    public function color(): Color
    {
        return match ($this) {
            self::Running, self::Queued => Color::Info,
            self::Succeeded => Color::Success,
            self::Failed => Color::Danger,
            self::Cancelled, self::Skipped => Color::Gray,
        };
    }
}
