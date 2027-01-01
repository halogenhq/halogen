<?php

declare(strict_types=1);

namespace Docs\Widgets\Period;

// #region widgets/dashboards/period-filters
use Carbon\CarbonImmutable;
use Halogen\Action\Input;
use Halogen\I18n\Timezone;

final readonly class SalesFilters implements Input
{
    public function __construct(public ?Period $period = null) {}

    /** @return array{CarbonImmutable, CarbonImmutable} The first and the last day of the period: the last 30 days, unless set. */
    public function days(): array
    {
        $today = CarbonImmutable::today(Timezone::current());
        $days = ($this->period ?? Period::Month)->days();

        return [$today->subDays($days - 1), $today];
    }
}
// #endregion widgets/dashboards/period-filters
