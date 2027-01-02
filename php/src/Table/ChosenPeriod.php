<?php

declare(strict_types=1);

namespace Halogen\Table;

use DateTimeImmutable;
use Halogen\Eloquent\ModelCast;
use Halogen\Eloquent\Moments;
use Illuminate\Database\Eloquent\Builder;
use Illuminate\Database\Eloquent\Model;

/** The period that a user chose in a `DateFilter::query()`, one end of which may be open. */
final readonly class ChosenPeriod
{
    /** @internal The first moment of the period, and the first after it. */
    public function __construct(private ?DateTimeImmutable $from, private ?DateTimeImmutable $end) {}

    /**
     * Keeps the records whose column falls in the period, both ends included, as a filter of that column keeps them. The
     * days and times of a moment are those of the page's time zone.
     *
     * @template TModel of Model
     *
     * @param  Builder<TModel>  $query
     * @return Builder<TModel>
     */
    public function filter(Builder $query, string $column): Builder
    {
        $model = $query->getModel();
        $isOfDays = ModelCast::isDay(ModelCast::of($model, $column));
        $stored = fn (DateTimeImmutable $at): string => $isOfDays ? $at->format('Y-m-d') : Moments::stored($model, $at);

        if ($this->from !== null) {
            $query->where($query->qualifyColumn($column), '>=', $stored($this->from));
        }
        if ($this->end !== null) {
            $query->where($query->qualifyColumn($column), '<', $stored($this->end));
        }

        return $query;
    }

    /** The first moment, or null for an open end. */
    public function first(): ?DateTimeImmutable
    {
        return $this->from;
    }

    /** The last moment, or null for an open end. */
    public function last(): ?DateTimeImmutable
    {
        return $this->end?->modify('-1 microsecond');
    }
}
