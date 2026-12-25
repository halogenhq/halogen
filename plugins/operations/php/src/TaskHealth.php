<?php

declare(strict_types=1);

namespace Halogen\Operations;

use Halogen\HasColor;
use Halogen\HasLabel;
use Halogen\Schema\Color;

/** How a scheduled task does. */
enum TaskHealth: string implements HasColor, HasLabel
{
    case Healthy = 'healthy';
    case Running = 'running';
    case Failed = 'failed';
    case Late = 'late';
    /** The monitor's table lacks the task until `schedule-monitor:sync` runs. */
    case NotSynced = 'not_synced';

    public function label(): string
    {
        return match ($this) {
            self::Healthy => __('Healthy'),
            self::Running => __('Running'),
            self::Failed => __('Failed'),
            self::Late => __('Late'),
            self::NotSynced => __('Not synced'),
        };
    }

    public function color(): Color
    {
        return match ($this) {
            self::Healthy => Color::Success,
            self::Running => Color::Info,
            self::Failed, self::Late => Color::Danger,
            self::NotSynced => Color::Warning,
        };
    }
}
