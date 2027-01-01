<?php

declare(strict_types=1);

namespace App\Admin\Dashboards;

use Carbon\CarbonImmutable;
use Halogen\Action\Input;
use Halogen\I18n\Timezone;

final readonly class DashboardFilters implements Input
{
    public function __construct(
        public ?Period $period = null,
        public ?CarbonImmutable $from = null,
        public ?CarbonImmutable $to = null,
        public ?int $category_id = null,
    ) {}

    /** @return array{CarbonImmutable, CarbonImmutable} The first and the last day: the last 30, unless one is set. */
    public function days(): array
    {
        $to = $this->to ?? CarbonImmutable::today(Timezone::current());
        $from = $this->from ?? $to->subDays(($this->period ?? Period::Month)->days() - 1);

        return [$from->min($to), $to];
    }

    public function hasDays(): bool
    {
        return $this->period !== null || $this->from !== null || $this->to !== null;
    }
}
