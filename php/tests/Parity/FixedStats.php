<?php

declare(strict_types=1);

namespace Halogen\Tests\Parity;

use Halogen\Widgets\Context;
use Halogen\Widgets\Stat;
use Halogen\Widgets\StatsOverview;
use Halogen\Widgets\StatsOverviewWidget;

final class FixedStats extends StatsOverviewWidget
{
    /** @param list<Stat<*>> $stats */
    public function __construct(private readonly string $name, private readonly string $heading, private readonly array $stats) {}

    public function name(): string
    {
        return $this->name;
    }

    public function heading(Context $context): string
    {
        return $this->heading;
    }

    public function content(Context $context): StatsOverview
    {
        return StatsOverview::make($this->stats);
    }
}
