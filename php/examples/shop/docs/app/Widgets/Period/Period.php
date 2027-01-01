<?php

declare(strict_types=1);

namespace Docs\Widgets\Period;

// #region widgets/dashboards/period-filters
use Halogen\HasLabel;

enum Period: string implements HasLabel
{
    case Week = 'week';
    case Month = 'month';
    case Quarter = 'quarter';

    public function label(): string
    {
        return match ($this) {
            self::Week => 'Last 7 days',
            self::Month => 'Last 30 days',
            self::Quarter => 'Last 90 days',
        };
    }

    public function days(): int
    {
        return match ($this) {
            self::Week => 7,
            self::Month => 30,
            self::Quarter => 90,
        };
    }
}
// #endregion widgets/dashboards/period-filters
