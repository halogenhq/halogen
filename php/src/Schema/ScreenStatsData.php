<?php

declare(strict_types=1);

namespace Halogen\Schema;

/** @internal */
final readonly class ScreenStatsData extends WireObject implements ScreenPartData
{
    protected const array TAGS = ['type' => 'stats'];

    public function __construct(public StatsOverview $stats) {}
}
