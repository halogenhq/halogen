<?php

declare(strict_types=1);

namespace Docs\Widgets\Filters;

// #region widgets/dashboards/4
use Carbon\CarbonImmutable;
use Halogen\Action\Input;
use Halogen\I18n\Timezone;

final readonly class ReportFilters implements Input
{
    public function __construct(
        public ?CarbonImmutable $from = null,
        public ?CarbonImmutable $to = null,
        public ?int $category_id = null,
    ) {}

    /** @return array{CarbonImmutable, CarbonImmutable} */
    public function days(): array
    {
        $to = $this->to ?? CarbonImmutable::today(Timezone::current());
        $from = $this->from ?? $to->subDays(29);

        return [$from->min($to), $to];
    }
}
// #endregion widgets/dashboards/4
