<?php

declare(strict_types=1);

namespace Halogen\Widgets;

use Carbon\CarbonImmutable;
use DateTimeInterface;
use Halogen\Eloquent\Column;
use Halogen\Eloquent\Moments;
use Halogen\Http\SafeUrl;
use Halogen\I18n\Catalogs;
use Halogen\I18n\Timezone;
use Halogen\Schema\Absent;
use Halogen\Schema\Color;
use Halogen\Schema\CustomColor;
use Halogen\Schema\CustomIcon;
use Halogen\Schema\FormattedValue;
use Halogen\Schema\Icon;
use Halogen\Schema\Map;
use Halogen\Schema\NumberFormat;
use Halogen\Schema\ProgressThreshold;
use Halogen\Schema\Stat as Schema;
use Halogen\Schema\StatComparison;
use Halogen\Schema\StatProgress;
use Halogen\Support\Codes;
use Illuminate\Database\Eloquent\Builder;
use Illuminate\Database\Eloquent\Model;
use InvalidArgumentException;
use LogicException;

/**
 * A figure with its label, and what tells more of it.
 *
 * @template TModel of Model
 */
final class Stat
{
    /** @var array{Column<Model, mixed>, StatRange|array{DateTimeInterface, DateTimeInterface}}|null */
    private ?array $compared = null;

    /** @var list<StatRange> */
    private array $ranges = [];

    private ?string $description = null;

    private Icon|CustomIcon|null $descriptionIcon = null;

    /** @var array<string, FormattedValue> */
    private array $descriptionValues = [];

    private Icon|CustomIcon|null $icon = null;

    private ?string $url = null;

    private Color|CustomColor|null $color = null;

    private Color|CustomColor|null $descriptionColor = null;

    private Color|CustomColor|null $chartColor = null;

    /** @var list<int|float> */
    private array $chart = [];

    private ?NumberFormat $numeric = null;

    private bool $isInMinorUnits = false;

    private int|float|string|null $target = null;

    /** @var array<int, Color|CustomColor> */
    private array $thresholds = [];

    /** @param int|float|string|Formatted|array{Calculation, Builder<TModel>}|null $value */
    private function __construct(private readonly string $label, private readonly int|float|string|Formatted|array|null $value) {}

    /**
     * A figure that the host computes. A text shows as it is, and an exact number as text shows as a number.
     *
     * @return self<never>
     */
    public static function make(string $label, int|float|string|Formatted|null $value): self
    {
        /** @var self<never> */
        return new self($label, $value);
    }

    /**
     * @internal
     *
     * @template TOf of Model
     *
     * @param  Builder<TOf>  $query
     * @return self<TOf>
     */
    public static function calculated(string $label, Builder $query, Calculation $calculation): self
    {
        return new self($label, [$calculation, $query]);
    }

    /**
     * @template TOf of Model
     *
     * @param  Builder<TOf>  $query
     * @return self<TOf>
     */
    public static function count(string $label, Builder $query): self
    {
        return new self($label, [new Calculation(Figure::Count), $query]);
    }

    /**
     * @template TOf of Model
     *
     * @param  Builder<TOf>  $query
     * @param  Column<TOf, int|float|numeric-string>  $column
     * @return self<TOf>
     */
    public static function sum(string $label, Builder $query, Column $column): self
    {
        return new self($label, [new Calculation(Figure::Sum, $column), $query]);
    }

    /**
     * @template TOf of Model
     *
     * @param  Builder<TOf>  $query
     * @param  Column<TOf, int|float|numeric-string>  $column
     * @return self<TOf>
     */
    public static function avg(string $label, Builder $query, Column $column): self
    {
        return new self($label, [new Calculation(Figure::Average, $column), $query]);
    }

    /**
     * @template TOf of Model
     *
     * @param  Builder<TOf>  $query
     * @param  Column<TOf, int|float|numeric-string>  $column
     * @return self<TOf>
     */
    public static function min(string $label, Builder $query, Column $column): self
    {
        return new self($label, [new Calculation(Figure::Min, $column), $query]);
    }

    /**
     * @template TOf of Model
     *
     * @param  Builder<TOf>  $query
     * @param  Column<TOf, int|float|numeric-string>  $column
     * @return self<TOf>
     */
    public static function max(string $label, Builder $query, Column $column): self
    {
        return new self($label, [new Calculation(Figure::Max, $column), $query]);
    }

    /**
     * Keeps the figure to the rows of the last days, and compares it with that of as many days before them.
     *
     * @param  Column<TModel, DateTimeInterface>  $date
     * @return $this
     */
    public function comparePrevious(Column $date, int $days): self
    {
        $this->compared = [$date, StatRange::days($days)];

        return $this;
    }

    /**
     * Keeps the figure to the rows from the first day to the last one, and compares it with that of as many days before
     * them. They are the days of a trend's `between()`, such as those of a dashboard's filter. While the last one is today
     * or later, both figures stop at the current time, so a day in progress compares with the same part of an earlier one.
     *
     * @param  Column<TModel, DateTimeInterface>  $date
     * @return $this
     */
    public function compareBetween(Column $date, DateTimeInterface $from, DateTimeInterface $to): self
    {
        $this->compared = [$date, [$from, $to]];

        return $this;
    }

    /**
     * What the user picks from in place of the days of `comparePrevious()`, which are one of them. The stats of a widget
     * share the pick.
     *
     * @return $this
     */
    public function ranges(StatRange ...$ranges): self
    {
        $this->ranges = array_values($ranges);

        return $this;
    }

    /** @return $this */
    public function icon(Icon|CustomIcon $icon): self
    {
        $this->icon = $icon;

        return $this;
    }

    /**
     * @param  string|ListUrl<*>  $url
     * @return $this
     */
    public function url(string|ListUrl $url): self
    {
        $this->url = SafeUrl::check((string) $url);

        return $this;
    }

    /** @return $this */
    public function description(string $description): self
    {
        $this->description = $description;

        return $this;
    }

    /** @return $this */
    public function descriptionIcon(Icon|CustomIcon $icon): self
    {
        $this->descriptionIcon = $icon;

        return $this;
    }

    /**
     * What `:name` stands for in the description.
     *
     * @return $this
     */
    public function descriptionValue(string $name, Formatted $value): self
    {
        $this->descriptionValues[$name] = $value->value;

        return $this;
    }

    /** @return $this */
    public function color(Color|CustomColor $color): self
    {
        $this->color = $color;

        return $this;
    }

    /** @return $this */
    public function descriptionColor(Color|CustomColor $color): self
    {
        $this->descriptionColor = $color;

        return $this;
    }

    /** @return $this */
    public function chartColor(Color|CustomColor $color): self
    {
        $this->chartColor = $color;

        return $this;
    }

    /**
     * A line under the figure.
     *
     * @param  list<int|float|TrendValue>  $points
     * @return $this
     */
    public function chart(array $points): self
    {
        $this->chart = array_map(fn (int|float|TrendValue $point): int|float => $point instanceof TrendValue ? $point->value : $point, $points);

        return $this;
    }

    /**
     * An amount in the currency of an ISO 4217 code, in the page's language or in a locale such as `vi-VN`.
     *
     * @return $this
     */
    public function money(string $currency, ?string $locale = null): self
    {
        $currency = strtoupper($currency);

        if (! Codes::isCurrency($currency)) {
            throw new InvalidArgumentException("The [{$this->label}] stat has the currency [{$currency}], which isn't an ISO 4217 code. Use its three letters, such as EUR.");
        }

        return $this->format(new NumberFormat(currency: $currency, locale: $locale === null ? Absent::Property : Catalogs::tag($locale)));
    }

    /**
     * Reads the figure and its target in the minor unit of the currency, as a sum of a column stored in cents: 500 shows
     * as $5.00 in US dollars and as ¥500 in yen. A figure without a currency shows as it is.
     *
     * @return $this
     */
    public function minorUnits(): self
    {
        $this->isInMinorUnits = true;

        return $this->format($this->numeric ?? new NumberFormat);
    }

    /** @return $this */
    public function numeric(?int $decimalPlaces = null, ?string $locale = null): self
    {
        return $this->format(new NumberFormat(decimalPlaces: $decimalPlaces ?? Absent::Property, locale: $locale === null ? Absent::Property : Catalogs::tag($locale)));
    }

    /**
     * Fills a bar as the figure nears it.
     *
     * @return $this
     */
    public function target(int|float|string|null $target): self
    {
        $this->target = $target ?? 0;

        return $this;
    }

    /**
     * Colors the bar from a share of the target up, in percent. The highest that the figure reaches wins.
     *
     * @param  array<int, Color|CustomColor>  $colors  By the share, as `[50 => Color::Warning]`.
     * @return $this
     */
    public function thresholds(array $colors): self
    {
        $this->thresholds = $colors + $this->thresholds;

        return $this;
    }

    /**
     * Warns as the figure nears its target, as the use of a quota does.
     *
     * @return $this
     */
    public function lowerIsBetter(): self
    {
        return $this->thresholds([75 => Color::Warning, 100 => Color::Danger]);
    }

    /** @internal */
    public function toSchema(?string $picked = null): Schema
    {
        [$value, $comparison, $range] = is_array($this->value) ? $this->figure($this->value[0], $this->value[1], $picked) : [$this->value, null, null];
        ksort($this->thresholds);

        if ($this->target === null && $this->thresholds !== []) {
            throw new LogicException("The [{$this->label}] stat colors a bar that it lacks: give it a `target()`.");
        }

        return new Schema(
            label: $this->label,
            value: $value instanceof Formatted ? $value->value->value : $value,
            chart: $this->chart ?: Absent::Property,
            chartColor: $this->chartColor ?? Absent::Property,
            color: $this->color ?? Absent::Property,
            comparison: $comparison ?? Absent::Property,
            description: $this->description ?? Absent::Property,
            descriptionColor: $this->descriptionColor ?? Absent::Property,
            descriptionIcon: $this->descriptionIcon ?? Absent::Property,
            descriptionValues: $this->descriptionValues === [] ? Absent::Property : new Map($this->descriptionValues),
            icon: $this->icon ?? Absent::Property,
            numeric: $this->numeric === null ? Absent::Property : new NumberFormat(
                currency: $this->numeric->currency,
                decimalPlaces: $this->numeric->decimalPlaces,
                locale: $this->numeric->locale,
                minorUnits: $this->isInMinorUnits ?: Absent::Property,
            ),
            progress: $this->target === null ? Absent::Property : new StatProgress(
                $this->target,
                array_map(fn (Color|CustomColor $color, int $from): ProgressThreshold => new ProgressThreshold($color, $from), $this->thresholds, array_keys($this->thresholds)) ?: Absent::Property,
            ),
            range: $range ?? Absent::Property,
            ranges: $range === null ? Absent::Property : array_map(fn (StatRange $offered): string => $offered->value, $this->ranges),
            url: $this->url ?? Absent::Property,
            valueFormat: $value instanceof Formatted ? $value->value->format : Absent::Property,
        );
    }

    /** @return $this */
    private function format(NumberFormat $format): self
    {
        if ($this->value instanceof Formatted) {
            throw new LogicException("The [{$this->label}] stat's value is a moment, a size or a length of time, which has a format of its own.");
        }

        $this->numeric = $format;

        return $this;
    }

    /**
     * @param  Builder<TModel>  $query
     * @return array{int|float|string|null, StatComparison|null, string|null}
     */
    private function figure(Calculation $calculation, Builder $query, ?string $picked): array
    {
        if ($this->compared === null) {
            if ($this->ranges !== []) {
                throw new LogicException("The [{$this->label}] stat offers ranges of no date: name it with `comparePrevious()`.");
            }

            return [$calculation->value($query), null, null];
        }

        [$date, $default] = $this->compared;
        $now = CarbonImmutable::now(Timezone::current());

        if (is_array($default)) {
            if ($this->ranges !== []) {
                throw new LogicException("The [{$this->label}] stat covers the days of `compareBetween()`, which no range replaces: leave out its `ranges()`, or compare with `comparePrevious()`.");
            }

            $days = StatDays::between($default[0], $default[1], $now);

            return [...$this->comparison($calculation, $query, $date, $days->current, $days->previous, $days->length), null];
        }

        $offered = array_map(fn (StatRange $range): string => $range->value, $this->ranges);

        if ($offered !== [] && ! in_array($default->value, $offered, true)) {
            throw new LogicException("The [{$this->label}] stat opens on {$default->value}, which its `ranges()` lack.");
        }

        $range = in_array($picked, $offered, true) ? StatRange::of((string) $picked) : $default;

        return [...$this->comparison($calculation, $query, $date, $range->current($now), $range->previous($now), $range->length($now)), $offered === [] ? null : $range->value];
    }

    /**
     * @param  Builder<TModel>  $query
     * @param  Column<Model, mixed>  $date
     * @param  array{CarbonImmutable, CarbonImmutable}  $current
     * @param  array{CarbonImmutable, CarbonImmutable}  $previous
     * @return array{int|float|string|null, StatComparison}
     */
    private function comparison(Calculation $calculation, Builder $query, Column $date, array $current, array $previous, int $days): array
    {
        [$value, $before] = array_map(fn (array $span) => $calculation->value(Moments::between($query, $date, ...$span)), [$current, $previous]);
        $change = $value === null || $before === null || $before == 0 ? null : ((float) $value - (float) $before) / abs((float) $before);

        return [$value, new StatComparison($change, $days)];
    }
}
