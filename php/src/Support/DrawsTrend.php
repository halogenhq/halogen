<?php

declare(strict_types=1);

namespace Halogen\Support;

use Closure;
use Halogen\Eloquent\RelatedColumn;
use Halogen\Schema\Color;
use Halogen\Schema\CustomColor;
use Halogen\Schema\Interval;
use Halogen\Widgets\Figure;
use Halogen\Widgets\RelatedTrend;

/** What a sparkline draws of a record's related ones over time. */
trait DrawsTrend
{
    private Color|CustomColor|null $color = null;

    private bool $changesLoaded = false;

    /** The step between two points, a day unless set. A week starts on Monday. */
    public function per(Interval $interval): static
    {
        return $this->trended(fn (RelatedTrend $trend) => $trend->interval = $interval);
    }

    /** That many points, up to the one that holds the current moment. */
    public function last(int $count): static
    {
        return $this->trended(fn (RelatedTrend $trend) => $trend->last = max($count, 1));
    }

    /** @param RelatedColumn<*, int|float|numeric-string> $column One of the same relation. */
    public function sum(RelatedColumn $column): static
    {
        return $this->trended(fn (RelatedTrend $trend) => $trend->of(Figure::Sum, $column));
    }

    /** @param RelatedColumn<*, int|float|numeric-string> $column One of the same relation. */
    public function avg(RelatedColumn $column): static
    {
        return $this->trended(fn (RelatedTrend $trend) => $trend->of(Figure::Average, $column));
    }

    /** @param RelatedColumn<*, int|float|numeric-string> $column One of the same relation. */
    public function min(RelatedColumn $column): static
    {
        return $this->trended(fn (RelatedTrend $trend) => $trend->of(Figure::Min, $column));
    }

    /** @param RelatedColumn<*, int|float|numeric-string> $column One of the same relation. */
    public function max(RelatedColumn $column): static
    {
        return $this->trended(fn (RelatedTrend $trend) => $trend->of(Figure::Max, $column));
    }

    public function color(Color|CustomColor $color): static
    {
        $this->color = $color;

        return $this;
    }

    /** @return list<string> */
    private function trendProblems(): array
    {
        return $this->changesLoaded ? ['loads its numbers, which per(), last(), sum(), avg(), min() and max() don\'t change.'] : [];
    }

    /** @param Closure(RelatedTrend): mixed $set */
    private function trended(Closure $set): static
    {
        if ($this->column instanceof RelatedTrend) {
            $set($this->column);
        } else {
            $this->changesLoaded = true;
        }

        return $this;
    }
}
