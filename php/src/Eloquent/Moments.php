<?php

declare(strict_types=1);

namespace Halogen\Eloquent;

use DateTimeInterface;
use DateTimeZone;
use Illuminate\Database\Eloquent\Builder;
use Illuminate\Database\Eloquent\Model;
use Illuminate\Support\Facades\Date;
use InvalidArgumentException;

/**
 * The rows whose date falls in a period.
 *
 * @internal
 */
final class Moments
{
    /**
     * A copy of the query from the first moment to the one before the last.
     *
     * @template TModel of Model
     *
     * @param  Builder<TModel>  $query
     * @param  Column<Model, mixed>  $column
     * @return Builder<TModel>
     */
    public static function between(Builder $query, Column $column, DateTimeInterface $from, DateTimeInterface $to): Builder
    {
        return self::keep(Conditions::grouped(clone $query), $column, $from, $to);
    }

    /**
     * Keeps the rows from the first moment to the one before the last.
     *
     * @template TModel of Model
     *
     * @param  Builder<TModel>  $query
     * @param  Column<Model, mixed>  $column
     * @return Builder<TModel>
     */
    public static function keep(Builder $query, Column $column, DateTimeInterface $from, DateTimeInterface $to): Builder
    {
        $kind = ValueKind::ofCast((string) $column->cast());

        if ($kind !== ValueKind::Date) {
            throw new InvalidArgumentException("[{$column->name()}] of {$column->model()} needs a cast to a date or a datetime.");
        }

        $isDay = ModelCast::isDay($column->cast());
        $stored = fn (DateTimeInterface $at): string => $isDay ? self::day($at) : self::stored($query->getModel(), $at);
        $name = $query->qualifyColumn($column->name());

        return $query->where($name, '>=', $stored($from))->where($name, '<', $stored($to));
    }

    /** As Eloquent writes it, in the application's time zone. SQLite compares it as text, so it has no more digits than that. */
    public static function stored(Model $model, DateTimeInterface $at): string
    {
        return (string) $model->fromDateTime(Date::instance($at)->setTimezone(new DateTimeZone(config()->string('app.timezone'))));
    }

    // The first day that starts no earlier.
    private static function day(DateTimeInterface $at): string
    {
        $at = Date::instance($at);
        $day = $at->copy()->startOfDay();

        return ($day->equalTo($at) ? $day : $day->addDay())->format('Y-m-d');
    }
}
