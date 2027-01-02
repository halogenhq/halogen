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
use Halogen\Schema\Color;
use Halogen\Schema\CustomColor;
use Illuminate\Database\Eloquent\Builder;
use Illuminate\Database\Eloquent\Model;

/**
 * The columns that place a record in time on a calendar or a planner.
 *
 * @internal
 */
final class Span
{
    /** @var Column<Model, mixed>|null */
    public ?Column $end = null;

    /** @var Column<Model, mixed>|null */
    public ?Column $title = null;

    public ?Closure $color = null;

    public bool $moves = true;

    /** @param Column<Model, mixed> $start */
    public function __construct(public readonly Column $start) {}

    /**
     * The span without what the user doesn't see, or null for one who doesn't see when a record starts.
     *
     * @param  callable(Column<Model, mixed>): bool  $isOpen
     */
    public function shownTo(callable $isOpen): ?self
    {
        $span = clone $this;
        $span->end = $this->end !== null && $isOpen($this->end) ? $this->end : null;
        $span->title = $this->title !== null && $isOpen($this->title) ? $this->title : null;
        // Without the end that it doesn't show, a move would leave it where it was.
        $span->moves = $this->moves && ($span->end !== null || $this->end === null);

        return $isOpen($this->start) ? $span : null;
    }

    /**
     * The columns that each record carries.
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
     * @return list<Column<Model, mixed>>
     */
    public function moved(): array
    {
        return ! $this->moves ? [] : ($this->end === null ? [$this->start] : [$this->start, $this->end]);
    }

    public function isBackwards(Model $record): bool
    {
        $end = $this->end === null ? null : $record->getAttribute($this->end->name());
        $start = $record->getAttribute($this->start->name());

        return $start instanceof DateTimeInterface && $end instanceof DateTimeInterface && $end < $start;
    }

    public function colorOf(Model $record): Color|CustomColor|null
    {
        $color = $this->color === null ? null : ($this->color)($record);

        return $color instanceof Color || $color instanceof CustomColor ? $color : null;
    }

    public static function day(string $date): DateTimeImmutable
    {
        return new DateTimeImmutable($date, new DateTimeZone(Timezone::current()));
    }

    /**
     * Keeps the records of the days from one to the one before another: those that start on them, and those that started before
     * and end later.
     *
     * @template TModel of Model
     *
     * @param  Builder<TModel>  $query
     */
    public function keep(Builder $query, DateTimeImmutable $from, DateTimeImmutable $until): void
    {
        $start = $query->qualifyColumn($this->start->name());
        $query->where($start, '<', Moments::written($this->start, $until))->where(function (Builder $query) use ($start, $from): void {
            $query->where($start, '>=', Moments::written($this->start, $from));
            if ($this->end !== null) {
                $query->orWhere($query->qualifyColumn($this->end->name()), $this->isOfDays() ? '>=' : '>', Moments::written($this->end, $from));
            }
        });
    }

    /** @return list<string> */
    public function problems(): array
    {
        return $this->end !== null && ModelCast::isDay($this->end->cast()) !== $this->isOfDays()
            ? ['starts a record at ['.$this->start->name().'] and ends it at ['.$this->end->name().'], one a day and the other a moment.'] : [];
    }

    public function isOfDays(): bool
    {
        return ModelCast::isDay($this->start->cast());
    }
}
