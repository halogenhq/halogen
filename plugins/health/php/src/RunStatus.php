<?php

declare(strict_types=1);

namespace Halogen\Health;

use Halogen\HasColor;
use Halogen\HasLabel;
use Halogen\Schema\Color;

/** How a run ended, which is how its worst check did. */
enum RunStatus: string implements HasColor, HasLabel
{
    case Passed = 'passed';
    case Warning = 'warning';
    case Failed = 'failed';

    public static function of(string $status): self
    {
        return match ($status) {
            'ok', 'skipped' => self::Passed,
            'warning' => self::Warning,
            default => self::Failed,
        };
    }

    public function label(): string
    {
        return match ($this) {
            self::Passed => __('Passed'),
            self::Warning => __('Warning'),
            self::Failed => __('Failed'),
        };
    }

    public function color(): Color
    {
        return match ($this) {
            self::Passed => Color::Success,
            self::Warning => Color::Warning,
            self::Failed => Color::Danger,
        };
    }
}
