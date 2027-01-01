<?php

declare(strict_types=1);

namespace Halogen\Table;

use Closure;
use DateTimeInterface;
use Halogen\Eloquent\Column;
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
    private Color|CustomColor|Absent $color = Absent::Property;

    private ?Closure $colorOf = null;

    private CalendarView $view = CalendarView::Month;

    private function __construct(
        /** @internal */
        public private(set) Span $span,
    ) {}

    /** @param Column<Model, DateTimeInterface> $start When a record starts, or its first day. */
    public static function make(Column $start): self
    {
        return new self(new Span($start));
    }

    /** @param Column<Model, DateTimeInterface> $end When a record ends, or its last day. Null ends it as it starts. */
    public function end(Column $end): self
    {
        $this->span->end = $end;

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
        $this->span->moves = false;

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
        $span = $this->span->shownTo($isOpen);
        if ($span === null) {
            return null;
        }
        $calendar = clone $this;
        $calendar->span = $span;

        return $calendar;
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
    public function keep(Builder $query, CalendarView $view, string $date): void
    {
        $day = Span::day($date);
        $month = $day->modify('first day of this month');
        $this->span->keep($query, ...match ($view) {
            CalendarView::Month => [$month->modify('-7 days'), $month->modify('+1 month')->modify('+7 days')],
            CalendarView::Week => [$day->modify('-6 days'), $day->modify('+7 days')],
            CalendarView::Day => [$day, $day->modify('+1 day')],
            CalendarView::Agenda => [$month, $month->modify('+1 month')],
        });
    }

    /** @internal */
    public function toSchema(): Schema
    {
        return new Schema(
            $this->span->start->name(),
            color: $this->color,
            defaultView: $this->view === CalendarView::Month ? Absent::Property : $this->view,
            end: $this->span->end?->name() ?? Absent::Property,
            title: $this->span->title?->name() ?? Absent::Property,
            withoutMoves: ! $this->span->moves ?: Absent::Property,
            withoutTime: $this->span->isOfDays() ?: Absent::Property,
        );
    }
}
