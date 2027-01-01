<?php

declare(strict_types=1);

namespace App\Admin\Dashboards;

use Halogen\HasLabel;

/** The days up to today that the home dashboard covers. The browser keeps its name, so the same choice covers other days the next morning. */
enum Period: string implements HasLabel
{
    case Week = 'week';
    case Month = 'month';
    case Quarter = 'quarter';

    public function label(): string
    {
        return match ($this) {
            self::Week => __('Last 7 days'),
            self::Month => __('Last 30 days'),
            self::Quarter => __('Last 90 days'),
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
