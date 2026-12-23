<?php

declare(strict_types=1);

namespace Halogen\Tests\Parity;

use Halogen\Widgets\Chart;
use Halogen\Widgets\ChartWidget;
use Halogen\Widgets\Context;

final class FixedChart extends ChartWidget
{
    /** @param array<string, string> $filters */
    public function __construct(private readonly string $name, private readonly string $heading, private readonly Chart $chart, private readonly array $filters = []) {}

    public function name(): string
    {
        return $this->name;
    }

    public function heading(Context $context): string
    {
        return $this->heading;
    }

    public function filters(): array
    {
        return $this->filters;
    }

    public function content(Context $context): Chart
    {
        return $this->chart;
    }
}
