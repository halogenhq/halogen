<?php

declare(strict_types=1);

namespace Halogen\Schema;

use DateTimeImmutable;

/** A range of days that moves with today, such as the last 7 days. */
enum DateRange: string
{
    case Today = 'today';
    case Yesterday = 'yesterday';
    case Last7Days = 'last_7_days';
    case Last30Days = 'last_30_days';
    case Next7Days = 'next_7_days';
    case Next30Days = 'next_30_days';
    case ThisWeek = 'this_week';
    case LastWeek = 'last_week';
    case ThisMonth = 'this_month';
    case LastMonth = 'last_month';
    case ThisQuarter = 'this_quarter';
    case LastQuarter = 'last_quarter';
    case ThisYear = 'this_year';
    case BeforeToday = 'before_today';
    case AfterToday = 'after_today';

    /**
     * @internal The first day and the last, both included, of a week that starts on `$weekStart`, from 0 for Sunday. Null for
     * an end that the range leaves open.
     *
     * @return array{DateTimeImmutable|null, DateTimeImmutable|null}
     */
    public function days(DateTimeImmutable $now, int $weekStart): array
    {
        $today = $now->setTime(0, 0);
        $month = $today->modify('first day of this month');
        $week = $today->modify('-'.(((int) $today->format('w') - $weekStart + 7) % 7).' days');
        $quarter = $month->modify('-'.(((int) $today->format('n') - 1) % 3).' months');

        return match ($this) {
            self::Today => [$today, $today],
            self::Yesterday => [$today->modify('-1 day'), $today->modify('-1 day')],
            self::Last7Days => [$today->modify('-6 days'), $today],
            self::Last30Days => [$today->modify('-29 days'), $today],
            self::Next7Days => [$today, $today->modify('+6 days')],
            self::Next30Days => [$today, $today->modify('+29 days')],
            self::ThisWeek => [$week, $week->modify('+6 days')],
            self::LastWeek => [$week->modify('-7 days'), $week->modify('-1 day')],
            self::ThisMonth => [$month, $month->modify('last day of this month')],
            self::LastMonth => [$month->modify('-1 month'), $month->modify('-1 day')],
            self::ThisQuarter => [$quarter, $quarter->modify('+3 months -1 day')],
            self::LastQuarter => [$quarter->modify('-3 months'), $quarter->modify('-1 day')],
            self::ThisYear => [$today->modify('first day of january this year'), $today->modify('last day of december this year')],
            self::BeforeToday => [null, $today->modify('-1 day')],
            self::AfterToday => [$today->modify('+1 day'), null],
        };
    }
}
