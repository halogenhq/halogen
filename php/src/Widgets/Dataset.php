<?php

declare(strict_types=1);

namespace Halogen\Widgets;

use Halogen\Schema\Absent;
use Halogen\Schema\ChartDataset;
use Halogen\Schema\ChartPoint;
use Halogen\Schema\Color;
use Halogen\Schema\CustomColor;

/** One line of a chart, its bars of one color or its slices. */
final class Dataset
{
    private Color|CustomColor|null $color = null;

    /** @var list<ListUrl<*>|null> */
    private array $urls = [];

    /**
     * @param  list<int|float>|null  $data
     * @param  list<ChartPoint>|null  $points
     */
    private function __construct(private readonly string $label, private readonly ?array $data, private readonly ?array $points = null) {}

    /** @param list<int|float> $data A value for each of the chart's labels. */
    public static function make(string $label, array $data): self
    {
        return new self($label, $data);
    }

    /** @param list<array{int|float, int|float}> $points The x and the y of each point of a scatter chart. */
    public static function points(string $label, array $points): self
    {
        return new self($label, null, array_map(fn (array $point): ChartPoint => new ChartPoint($point[0], $point[1]), $points));
    }

    /** @param list<array{int|float, int|float, int|float}> $bubbles The x and the y of each, and its radius in pixels. */
    public static function bubbles(string $label, array $bubbles): self
    {
        return new self($label, null, array_map(fn (array $bubble): ChartPoint => new ChartPoint(...$bubble), $bubbles));
    }

    public function color(Color|CustomColor $color): self
    {
        $this->color = $color;

        return $this;
    }

    /**
     * The records behind each value or point, in their order, and null for one without a list. The table of values links
     * to those that the user may see. A `Trend` and a `Partition` link their own with `urlUsing()`.
     *
     * @param  list<ListUrl<*>|null>  $urls
     */
    public function urls(array $urls): self
    {
        $this->urls = $urls;

        return $this;
    }

    /** @internal */
    public function toSchema(): ChartDataset
    {
        return new ChartDataset($this->label, $this->color ?? Absent::Property, $this->data ?? Absent::Property, $this->points ?? Absent::Property, ListUrl::shown($this->urls) ?? Absent::Property);
    }
}
