<?php

declare(strict_types=1);

namespace Halogen\Schema;

/** @internal */
final readonly class ScreenChartData extends WireObject implements ScreenPartData
{
    protected const array TAGS = ['type' => 'chart'];

    public function __construct(public Chart $chart) {}
}
