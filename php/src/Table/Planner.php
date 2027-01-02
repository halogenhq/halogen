<?php

declare(strict_types=1);

namespace Halogen\Table;

use Carbon\CarbonImmutable;
use Closure;
use DateTimeImmutable;
use DateTimeInterface;
use Halogen\Eloquent\Column;
use Halogen\Eloquent\RelatedColumn;
use Halogen\Form\OfferedRecords;
use Halogen\Form\OptionSettings;
use Halogen\Schema\Absent;
use Halogen\Schema\Color;
use Halogen\Schema\CustomColor;
use Halogen\Schema\Planner as Schema;
use Halogen\Schema\PlannerHours;
use Halogen\Schema\PlannerView;
use Halogen\Schema\UnavailableTime;
use Illuminate\Database\Eloquent\Builder;
use Illuminate\Database\Eloquent\Model;
use Illuminate\Support\Facades\Date;

/**
 * Shows the records in a row for each related record, such as a room or a person, over the hours of a day or the days of a
 * week or a month. One that the user moves writes when it starts and ends and whose row it is in through the form's fields of
 * those columns, as a cell of the list does.
 */
final class Planner
{
    /** @var RelatedColumn<*, mixed>|null */
    private ?RelatedColumn $row = null;

    private bool $isNullable = false;

    private ?int $optionsLimit = null;

    private Color|CustomColor|Absent $color = Absent::Property;

    private ?PlannerView $view = null;

    private ?PlannerHours $hours = null;

    private ?Closure $unavailable = null;

    private function __construct(
        /** @internal */
        public private(set) Span $span,
    ) {}

    /** @param Column<Model, DateTimeInterface> $start When a record starts, or its first day. */
    public static function make(Column $start): self
    {
        return new self(new Span($start));
    }

    /** @param Column<Model, DateTimeInterface> $end When a record ends, or its last day. Null gives it an hour, or a day. */
    public function end(Column $end): self
    {
        $this->span->end = $end;

        return $this;
    }

    /**
     * A row for each related record that the user lists, by its title: `$visit->practitioner->name`.
     *
     * @param  RelatedColumn<*, mixed>  $title
     */
    public function relationship(RelatedColumn $title): self
    {
        $this->row = $title;

        return $this;
    }

    /** Starts with a row of the records without a related one. */
    public function nullable(): self
    {
        $this->isNullable = true;

        return $this;
    }

    /** How many related records have a row, the first by title, which are 50 unless set. */
    public function optionsLimit(int $limit): self
    {
        $this->optionsLimit = $limit;

        return $this;
    }

    /** @param Column<Model, string> $title What names a record, in place of the resource's record title. */
    public function title(Column $title): self
    {
        $this->span->title = $title;

        return $this;
    }

    /** What draws the records, in place of the panel's primary color. */
    public function color(Color|CustomColor $color): self
    {
        $this->color = $color;

        return $this;
    }

    /**
     * The color of each record, or null for the planner's own. The list's rows keep their look. Nobody reads a color alone,
     * so the title says what it does.
     *
     * @template TModel of Model
     *
     * @param  Closure(TModel): (Color|CustomColor|null)  $color
     */
    public function colorUsing(Closure $color): self
    {
        $this->span->color = $color;

        return $this;
    }

    /** What it opens on, in place of the day, or of the week for columns of days. */
    public function defaultView(PlannerView $view): self
    {
        $this->view = $view;

        return $this;
    }

    /** The hours that the day shows, as in `hours('08:00', '18:00')`, which widen for a record outside them. `24:00` ends the day. */
    public function hours(string $from, string $until): self
    {
        $this->hours = new PlannerHours($from, $until === '00:00' ? '24:00' : $until);

        return $this;
    }

    /**
     * Shades the time that a row isn't free, such as a person's leave or a room's repairs, and refuses nothing. The closure
     * runs once for a page, with the keys of its rows and the period that it shows, until the last day for columns of days and
     * otherwise until the moment that it ends. It returns the key of a row, a start and an end for each stretch.
     *
     * @template TKey of int|string
     *
     * @param  Closure(list<TKey>, CarbonImmutable, CarbonImmutable): iterable<array{TKey, DateTimeInterface, DateTimeInterface}>  $unavailable
     */
    public function unavailableUsing(Closure $unavailable): self
    {
        $this->unavailable = $unavailable;

        return $this;
    }

    /** Keeps each record at its time and in its row. */
    public function withoutMoves(): self
    {
        $this->span->moves = false;

        return $this;
    }

    /** @internal What it shows for the view that a query string asks. Columns of days have no hours. */
    public function viewOf(?PlannerView $asked): PlannerView
    {
        return ($asked === PlannerView::Day && $this->span->isOfDays() ? null : $asked) ?? $this->view ?? ($this->span->isOfDays() ? PlannerView::Week : PlannerView::Day);
    }

    /**
     * The planner without what the user doesn't see, or null for one who doesn't see when a record starts or its row.
     *
     * @internal
     *
     * @param  callable(Column<Model, mixed>|RelatedColumn<*, mixed>): bool  $isOpen
     */
    public function shownTo(callable $isOpen): ?self
    {
        $span = $this->span->shownTo($isOpen);
        if ($span === null || $this->row === null || ! $isOpen($this->row->foreignKey()) || ! $isOpen($this->row)) {
            return null;
        }
        $planner = clone $this;
        $planner->span = $span;

        return $planner;
    }

    /**
     * The column whose value is a record's row.
     *
     * @internal
     *
     * @return Column<Model, mixed>|null
     */
    public function row(): ?Column
    {
        return $this->row?->foreignKey();
    }

    /** @internal */
    public function offeredRecords(): ?OfferedRecords
    {
        return $this->row === null ? null : OfferedRecords::of($this->row, $this->optionsLimit === null ? new OptionSettings : new OptionSettings($this->optionsLimit));
    }

    /**
     * The rows beside those of the related records.
     *
     * @internal
     *
     * @return list<null>
     */
    public function values(): array
    {
        return $this->isNullable ? [null] : [];
    }

    /**
     * Keeps the records of the days that the view may show around the date, whichever day a week starts on.
     *
     * @internal
     *
     * @template TModel of Model
     *
     * @param  Builder<TModel>  $query
     */
    public function keep(Builder $query, PlannerView $view, string $date): void
    {
        $this->span->keep($query, ...self::period($view, $date));
    }

    /**
     * When each row isn't free, by its key.
     *
     * @internal
     *
     * @param  list<string>  $keys
     * @return array<string|int, non-empty-list<UnavailableTime>>
     */
    public function unavailable(array $keys, PlannerView $view, string $date): array
    {
        if ($this->unavailable === null || $this->row === null || $keys === []) {
            return [];
        }
        [$from, $until] = self::period($view, $date);
        // As Eloquent compares a moment, in the application's time zone.
        $zone = config()->string('app.timezone');
        $at = fn (DateTimeImmutable $at): CarbonImmutable => $this->span->isOfDays() ? new CarbonImmutable($at->format('Y-m-d'), $zone) : CarbonImmutable::instance($at)->setTimezone($zone);
        $rows = array_map($this->row->key(...), $keys);
        /** @var iterable<array{int|string, DateTimeInterface, DateTimeInterface}> $found */
        $found = ($this->unavailable)($rows, $at($from), $at($this->span->isOfDays() ? $until->modify('-1 day') : $until));
        $stretches = [];
        foreach ($found as [$row, $start, $end]) {
            $stretches[$row][] = new UnavailableTime($this->written($end), $this->written($start));
        }

        return $stretches;
    }

    /**
     * @internal
     *
     * @return list<string>
     */
    public function problems(): array
    {
        $isHour = fn (string $hour): bool => preg_match('/^([01]\d|2[0-3]):[0-5]\d$/D', $hour) === 1;
        $start = $this->span->start->name();

        return [...$this->span->problems(), ...array_keys(array_filter([
            'has no rows: call relationship().' => $this->row === null,
            'has a row for each related record, which needs a belongs-to relation.' => $this->row !== null && ! $this->row->isBelongsTo(),
            'shows no row: give optionsLimit() one at least.' => $this->optionsLimit !== null && $this->optionsLimit < 1,
            "starts a record at [{$start}], a day, which has no hours: open it on the week or the month." => $this->view === PlannerView::Day && $this->span->isOfDays(),
            "starts a record at [{$start}], a day, which has no hours: drop hours()." => $this->hours !== null && $this->span->isOfDays(),
            "shows the hours from [{$this->hours?->from}] until [{$this->hours?->until}], which aren't two times of a day such as 08:00." => $this->hours !== null && ! ($isHour($this->hours->from) && ($isHour($this->hours->until) || $this->hours->until === '24:00')),
            "has hours that end at [{$this->hours?->until}], which isn't after [{$this->hours?->from}]." => $this->hours !== null && $this->hours->until <= $this->hours->from,
        ]))];
    }

    /** @internal */
    public function toSchema(): Schema
    {
        return new Schema(
            (string) $this->row()?->name(),
            $this->span->start->name(),
            color: $this->color,
            defaultView: $this->view ?? Absent::Property,
            end: $this->span->end?->name() ?? Absent::Property,
            hours: $this->hours ?? Absent::Property,
            title: $this->span->title?->name() ?? Absent::Property,
            withoutMoves: ! $this->span->moves ?: Absent::Property,
            withoutTime: $this->span->isOfDays() ?: Absent::Property,
        );
    }

    /** @return array{DateTimeImmutable, DateTimeImmutable} */
    private static function period(PlannerView $view, string $date): array
    {
        $day = Span::day($date);
        $month = $day->modify('first day of this month');

        return match ($view) {
            PlannerView::Day => [$day, $day->modify('+1 day')],
            PlannerView::Week => [$day->modify('-6 days'), $day->modify('+7 days')],
            PlannerView::Month => [$month, $month->modify('+1 month')],
        };
    }

    // As a record's JSON has it.
    private function written(DateTimeInterface $at): string
    {
        return $this->span->isOfDays() ? $at->format('Y-m-d') : (string) Date::instance($at)->toJSON();
    }
}
