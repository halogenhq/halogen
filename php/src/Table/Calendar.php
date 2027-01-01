<?php

declare(strict_types=1);

namespace Halogen\Table;

use Closure;
use DateTimeImmutable;
use DateTimeInterface;
use DateTimeZone;
use Halogen\Eloquent\Column;
use Halogen\Eloquent\ModelCast;
use Halogen\Eloquent\Moments;
use Halogen\I18n\Timezone;
use Halogen\Schema\Absent;
use Halogen\Schema\Calendar as Schema;
use Halogen\Schema\CalendarView;
use Halogen\Schema\Color;
use Halogen\Schema\CustomColor;
use Illuminate\Database\Eloquent\Builder;
use Illuminate\Database\Eloquent\Model;

/**
 * Shows the records on the days of a calendar. One that the user moves writes when it starts and ends through the form's
 * fields of those columns, as a cell of the list does.
 */
final class Calendar
{
    /** @var Column<Model, mixed>|null */
    private ?Column $end = null;

    /** @var Column<Model, mixed>|null */
    private ?Column $title = null;

    private Color|CustomColor|Absent $color = Absent::Property;

    private ?Closure $colorOf = null;

    private CalendarView $view = CalendarView::Month;

    private bool $moves = true;

    /** @param Column<Model, mixed> $start */
    private function __construct(
        /** @internal */
        public readonly Column $start,
    ) {}

    /** @param Column<Model, DateTimeInterface> $start When a record starts, or its first day. */
    public static function make(Column $start): self
    {
        return new self($start);
    }

    /** @param Column<Model, DateTimeInterface> $end When a record ends, or its last day. Null ends it as it starts. */
    public function end(Column $end): self
    {
        $this->end = $end;

        return $this;
    }

    /** @param Column<Model, string> $title What names a record, in place of the resource's record title. */
    public function title(Column $title): self
    {
        $this->title = $title;

        return $this;
    }

    /** What draws the records, in place of the panel's primary color. */
    public function color(Color|CustomColor $color): self
    {
        $this->color = $color;

        return $this;
    }

    /**
     * The color of each record, or null for the calendar's own. The list's rows keep their look. Nobody reads a color alone,
     * so the title says what it does.
     *
     * @template TModel of Model
     *
     * @param  Closure(TModel): (Color|CustomColor|null)  $color
     */
    public function colorUsing(Closure $color): self
    {
        $this->colorOf = $color;

        return $this;
    }

    public function defaultView(CalendarView $view): self
    {
        $this->view = $view;

        return $this;
    }

    /** Keeps each record at its time. */
    public function withoutMoves(): self
    {
        $this->moves = false;

        return $this;
    }

    /** @internal */
    public function colorOf(Model $record): Color|CustomColor|null
    {
        $color = $this->colorOf === null ? null : ($this->colorOf)($record);

        return $color instanceof Color || $color instanceof CustomColor ? $color : null;
    }

    /** @internal */
    public function view(): CalendarView
    {
        return $this->view;
    }

    /**
     * The calendar without what the user doesn't see, or null for one who doesn't see when a record starts.
     *
     * @internal
     *
     * @param  callable(Column<Model, mixed>): bool  $isOpen
     */
    public function shownTo(callable $isOpen): ?self
    {
        $calendar = clone $this;
        $calendar->end = $this->end !== null && $isOpen($this->end) ? $this->end : null;
        $calendar->title = $this->title !== null && $isOpen($this->title) ? $this->title : null;
        // Without the end that it doesn't show, a move would leave it where it was.
        $calendar->moves = $this->moves && ($calendar->end !== null || $this->end === null);

        return $isOpen($this->start) ? $calendar : null;
    }

    /**
     * The columns that each record carries.
     *
     * @internal
     *
     * @return list<Column<Model, mixed>>
     */
    public function columns(): array
    {
        return array_values(array_filter([$this->start, $this->end, $this->title]));
    }

    /**
     * The columns that a move and a resize write.
     *
     * @internal
     *
     * @return list<Column<Model, mixed>>
     */
    public function moved(): array
    {
        return ! $this->moves ? [] : ($this->end === null ? [$this->start] : [$this->start, $this->end]);
    }

    /** @internal The column that a move takes along with the start. */
    public function follows(): ?string
    {
        return $this->end?->name();
    }

    /** @internal */
    public function isBackwards(Model $record): bool
    {
        $end = $this->end === null ? null : $record->getAttribute($this->end->name());
        $start = $record->getAttribute($this->start->name());

        return $start instanceof DateTimeInterface && $end instanceof DateTimeInterface && $end < $start;
    }

    /**
     * Keeps the records of the days that the view may show around the date, whichever day a week starts on: those that start
     * on them, and those that started before and end later.
     *
     * @internal
     *
     * @template TModel of Model
     *
     * @param  Builder<TModel>  $query
     */
    public function keep(Builder $query, CalendarView $view, string $date): void
    {
        $day = new DateTimeImmutable($date, new DateTimeZone(Timezone::current()));
        $month = $day->modify('first day of this month');
        [$from, $until] = match ($view) {
            CalendarView::Month => [$month->modify('-7 days'), $month->modify('+1 month')->modify('+7 days')],
            CalendarView::Week => [$day->modify('-6 days'), $day->modify('+7 days')],
            CalendarView::Day => [$day, $day->modify('+1 day')],
            CalendarView::Agenda => [$month, $month->modify('+1 month')],
        };
        $start = $query->qualifyColumn($this->start->name());
        $query->where($start, '<', Moments::written($this->start, $until))->where(function (Builder $query) use ($start, $from): void {
            $query->where($start, '>=', Moments::written($this->start, $from));
            if ($this->end !== null) {
                $query->orWhere($query->qualifyColumn($this->end->name()), $this->isOfDays() ? '>=' : '>', Moments::written($this->end, $from));
            }
        });
    }

    /**
     * @internal
     *
     * @return list<string>
     */
    public function problems(): array
    {
        return $this->end !== null && ModelCast::isDay($this->end->cast()) !== $this->isOfDays()
            ? ['starts a record at ['.$this->start->name().'] and ends it at ['.$this->end->name().'], one a day and the other a moment'] : [];
    }

    /** @internal */
    public function toSchema(): Schema
    {
        return new Schema(
            $this->start->name(),
            color: $this->color,
            defaultView: $this->view === CalendarView::Month ? Absent::Property : $this->view,
            end: $this->end?->name() ?? Absent::Property,
            title: $this->title?->name() ?? Absent::Property,
            withoutMoves: ! $this->moves ?: Absent::Property,
            withoutTime: $this->isOfDays() ?: Absent::Property,
        );
    }

    private function isOfDays(): bool
    {
        return ModelCast::isDay($this->start->cast());
    }
}
