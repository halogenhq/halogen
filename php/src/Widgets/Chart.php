<?php

declare(strict_types=1);

namespace Halogen\Widgets;

use Halogen\I18n\Catalogs;
use Halogen\Icons\IconDrawings;
use Halogen\Schema\Absent;
use Halogen\Schema\Chart as Schema;
use Halogen\Schema\ChartDataset;
use Halogen\Schema\ChartFilter;
use Halogen\Schema\ChartType;
use Halogen\Schema\Curve;
use Halogen\Schema\Interval;
use Halogen\Schema\NumberFormat;

/** What a `ChartWidget` draws. */
final class Chart
{
    /** @var list<string> */
    private array $labels = [];

    /** @var list<Dataset> */
    private array $datasets = [];

    private ?Interval $interval = null;

    private bool $isPartial = false;

    private bool $isStacked = false;

    private bool $isHorizontal = false;

    private bool $isCollapsible = false;

    private ?Curve $curve = null;

    private ?int $maxHeight = null;

    private ?string $locale = null;

    private ?NumberFormat $yAxis = null;

    private ?EmptyState $emptyState = null;

    private function __construct(private readonly ChartType $type) {}

    public static function make(ChartType $type): self
    {
        return new self($type);
    }

    public static function line(): self
    {
        return new self(ChartType::Line);
    }

    public static function bar(): self
    {
        return new self(ChartType::Bar);
    }

    public static function area(): self
    {
        return new self(ChartType::Area);
    }

    public static function pie(): self
    {
        return new self(ChartType::Pie);
    }

    public static function doughnut(): self
    {
        return new self(ChartType::Doughnut);
    }

    public static function radar(): self
    {
        return new self(ChartType::Radar);
    }

    public static function polarArea(): self
    {
        return new self(ChartType::PolarArea);
    }

    public static function scatter(): self
    {
        return new self(ChartType::Scatter);
    }

    public static function bubble(): self
    {
        return new self(ChartType::Bubble);
    }

    /** @param list<string> $labels */
    public function labels(array $labels): self
    {
        $this->labels = $labels;

        return $this;
    }

    public function dataset(Dataset $dataset): self
    {
        $this->datasets[] = $dataset;

        return $this;
    }

    /**
     * A dataset over the buckets of the trend, whose dates are the chart's labels.
     *
     * @param  non-empty-list<TrendValue>  $trend
     */
    public function trend(string $label, array $trend): self
    {
        $this->interval = $trend[0]->interval;
        $this->isPartial = $trend[count($trend) - 1]->isPartial;

        return $this->labels(array_map(fn (TrendValue $value): string => $value->label(), $trend))
            ->dataset(Dataset::make($label, array_map(fn (TrendValue $value): int|float => $value->value, $trend))->urls(array_map(fn (TrendValue $value): ?ListUrl => $value->url, $trend)));
    }

    /**
     * A dataset of the groups of the partition, whose names are the chart's labels.
     *
     * @param  list<PartitionValue>  $partition
     */
    public function partition(string $label, array $partition): self
    {
        return $this->labels(array_map(fn (PartitionValue $value): string => $value->label, $partition))
            ->dataset(Dataset::make($label, array_map(fn (PartitionValue $value): int|float => $value->value, $partition))->urls(array_map(fn (PartitionValue $value): ?ListUrl => $value->url, $partition)));
    }

    public function stacked(): self
    {
        $this->isStacked = true;

        return $this;
    }

    public function horizontal(): self
    {
        $this->isHorizontal = true;

        return $this;
    }

    public function collapsible(): self
    {
        $this->isCollapsible = true;

        return $this;
    }

    public function curve(Curve $curve): self
    {
        $this->curve = $curve;

        return $this;
    }

    public function maxHeight(int $pixels): self
    {
        $this->maxHeight = $pixels;

        return $this;
    }

    /** Writes the dates and the values as a locale such as `vi-VN` does, in place of the page's. */
    public function locale(string $locale): self
    {
        $this->locale = Catalogs::tag($locale);

        return $this;
    }

    public function yAxis(NumberFormat $format): self
    {
        $this->yAxis = $format;

        return $this;
    }

    public function emptyState(EmptyState $emptyState): self
    {
        $this->emptyState = $emptyState;

        return $this;
    }

    /** @internal */
    public function toSchema(?ChartFilter $filter = null): Schema
    {
        $emptyState = $this->emptyState?->toSchema();

        return new Schema(
            datasets: array_map(fn (Dataset $dataset): ChartDataset => $dataset->toSchema(), $this->datasets),
            labels: $this->labels,
            type: $this->type,
            collapsible: $this->isCollapsible ?: Absent::Property,
            curve: $this->curve ?? Absent::Property,
            emptyState: $emptyState ?? Absent::Property,
            filter: $filter ?? Absent::Property,
            horizontal: $this->isHorizontal ?: Absent::Property,
            iconNodes: IconDrawings::in($emptyState) ?? Absent::Property,
            interval: $this->interval ?? Absent::Property,
            locale: $this->locale ?? Absent::Property,
            maxHeight: $this->maxHeight ?? Absent::Property,
            partial: $this->interval === null ? Absent::Property : $this->isPartial,
            stacked: $this->isStacked ?: Absent::Property,
            yAxis: $this->yAxis ?? Absent::Property,
        );
    }
}
