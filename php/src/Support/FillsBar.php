<?php

declare(strict_types=1);

namespace Halogen\Support;

use Closure;
use Halogen\Eloquent\Column as ModelColumn;
use Halogen\Schema\Absent;
use Halogen\Schema\Color;
use Halogen\Schema\CustomColor;
use Halogen\Schema\ProgressThreshold;

/** What fills a progress bar, and what colors it. */
trait FillsBar
{
    /**
     * @internal
     *
     * @var ModelColumn<*, mixed>|Closure|int|float|null
     */
    public private(set) ModelColumn|Closure|int|float|null $maximum = null;

    private Color|CustomColor|null $color = null;

    /** @var array<int, Color|CustomColor> */
    private array $thresholds = [];

    /** Fills the bar at the same number, above zero, on every record. */
    public function maxValue(int|float $value): static
    {
        $this->maximum = $value;

        return $this;
    }

    /**
     * Fills the bar at the record's own value of another column. A user who may not see that column sees the number alone.
     *
     * @param  ModelColumn<*, int|float|numeric-string>  $column
     */
    public function max(ModelColumn $column): static
    {
        $this->maximum = $column;

        return $this;
    }

    /**
     * Fills the bar at the number that the closure returns, or shows the value alone for null. Everyone who sees the bar reads it.
     *
     * @template TRecord of object
     *
     * @param  Closure(TRecord): (int|float|null)  $value
     */
    public function maxUsing(Closure $value): static
    {
        $this->maximum = $value;

        return $this;
    }

    /** The color of the bar below its thresholds. */
    public function color(Color|CustomColor $color): static
    {
        $this->color = $color;

        return $this;
    }

    /**
     * Colors the bar from a share of its maximum up, in percent. The highest that the value reaches wins.
     *
     * @param  array<int, Color|CustomColor>  $colors  By the share, as `[50 => Color::Warning]`.
     */
    public function thresholds(array $colors): static
    {
        $this->thresholds = $colors + $this->thresholds;
        ksort($this->thresholds);

        return $this;
    }

    /** Warns from 75% and shows danger from 100%, for a number that is worse the nearer it comes to its maximum. */
    public function lowerIsBetter(): static
    {
        return $this->thresholds([75 => Color::Warning, 100 => Color::Danger]);
    }

    /** @internal For a user who may not see the column that holds it. */
    public function withoutMaximum(): static
    {
        $bar = clone $this;
        $bar->maximum = null;

        return $bar;
    }

    /**
     * @internal
     *
     * @param  array<mixed>  $held  The record's values, by column.
     */
    public function maximumOf(object $record, array $held): int|float|string|null
    {
        $value = match (true) {
            $this->maximum instanceof ModelColumn => $held[$this->maximum->name()] ?? null,
            $this->maximum instanceof Closure => ($this->maximum)($record),
            default => null,
        };

        return (is_int($value) || is_float($value) || is_string($value)) && is_numeric($value) && $value > 0 ? $value : null;
    }

    /** @return list<string> */
    private function barProblems(): array
    {
        return array_keys(array_filter([
            'has nothing that fills its bar: set it with maxValue(), max() or maxUsing().' => $this->maximum === null,
            'has a maxValue() that no bar fills at: give it a number above zero.' => (is_int($this->maximum) || is_float($this->maximum)) && ! ($this->maximum > 0 && is_finite((float) $this->maximum)),
            'has a threshold below 0%.' => array_any(array_keys($this->thresholds), fn (int $from): bool => $from < 0),
        ]));
    }

    private function fixedMaximum(): int|float|Absent
    {
        return is_int($this->maximum) || is_float($this->maximum) ? $this->maximum : Absent::Property;
    }

    /** @return list<ProgressThreshold>|Absent */
    private function barThresholds(): array|Absent
    {
        return array_map(fn (int $from, Color|CustomColor $color): ProgressThreshold => new ProgressThreshold($color, $from), array_keys($this->thresholds), $this->thresholds) ?: Absent::Property;
    }
}
