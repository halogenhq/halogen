<?php

declare(strict_types=1);

namespace Halogen\Eloquent;

use Halogen\Schema\Interval;
use Illuminate\Database\Eloquent\Builder;
use Illuminate\Database\Eloquent\Model;
use Illuminate\Database\MySqlConnection;
use LogicException;
use SortDirection;

/**
 * The SQL of a search, of a sort and of a period, by the engine of the query's connection.
 *
 * @internal
 */
final class Dialect
{
    // A backslash is an escape of MySQL's own string literals.
    private const string ESCAPE = '!';

    /**
     * Keeps the rows whose column contains the term, whatever its case and its accents. PostgreSQL needs the `unaccent`
     * extension for the accents, and SQLite folds the case of ASCII letters alone.
     *
     * @template TModel of Model
     *
     * @param  Builder<TModel>  $query
     */
    public static function whereContains(Builder $query, string $column, string $term, string $boolean = 'and'): void
    {
        self::whereLike($query, $column, $term, $boolean);
    }

    /**
     * As `whereContains()`, where the text starts with the term, or ends with it.
     *
     * @template TModel of Model
     *
     * @param  Builder<TModel>  $query
     */
    public static function whereLike(Builder $query, string $column, string $term, string $boolean = 'and', bool $startsWith = false, bool $endsWith = false): void
    {
        $text = $query->getQuery()->getGrammar()->wrap($query->qualifyColumn($column));
        $like = match (self::engine($query)) {
            'pgsql' => "unaccent(cast({$text} as text)) ilike unaccent(?)",
            'mysql' => "convert({$text} using utf8mb4) collate utf8mb4_0900_ai_ci like ?",
            'mariadb' => "convert({$text} using utf8mb4) collate utf8mb4_uca1400_ai_ci like ?",
            default => "{$text} like ?",
        };
        $pattern = ($startsWith ? '' : '%').strtr($term, [self::ESCAPE => self::ESCAPE.self::ESCAPE, '%' => self::ESCAPE.'%', '_' => self::ESCAPE.'_']).($endsWith ? '' : '%');

        $query->whereRaw(new Sql($like." escape '".self::ESCAPE."'"), [$pattern], $boolean);
    }

    /**
     * Compares a number that its digits write, which may be past what the column's type holds.
     *
     * @template TModel of Model
     *
     * @param  Builder<TModel>  $query
     * @param  '>='|'<='|'='  $operator
     */
    public static function whereNumber(Builder $query, string $column, string $operator, string $number): void
    {
        $name = $query->getQuery()->getGrammar()->wrap($query->qualifyColumn($column));
        $value = match (self::engine($query)) {
            'pgsql' => 'cast(? as numeric)',
            'mysql', 'mariadb' => 'cast(? as decimal(65, 30))',
            default => 'cast(? as numeric)',
        };
        $query->whereRaw(new Sql("{$name} {$operator} {$value}"), [$number]);
    }

    /**
     * Orders by the SQL of a value, with the rows without one last in both directions and the case of text aside.
     *
     * @template TModel of Model
     *
     * @param  Builder<TModel>  $query
     * @param  list<mixed>  $bindings
     */
    public static function orderBy(Builder $query, string $sql, SortDirection $direction, array $bindings = []): void
    {
        $engine = self::engine($query);
        $isDescending = $direction === SortDirection::Descending;
        // PostgreSQL's own order puts them first going down, and the other engines' going up.
        if ($isDescending === ($engine === 'pgsql')) {
            $query->orderBy(new Sql("{$sql} is null"))->getQuery()->addBinding($bindings, 'order');
        }
        $query->orderBy(new Sql($engine === 'sqlite' ? "{$sql} collate nocase" : $sql), $direction)->getQuery()->addBinding($bindings, 'order');
    }

    /**
     * Orders by the place of the value in the list. The values outside it follow, and then the rows without one.
     *
     * @template TModel of Model
     *
     * @param  Builder<TModel>  $query
     * @param  list<string>  $values
     */
    public static function orderByPlace(Builder $query, string $sql, array $values, SortDirection $direction): void
    {
        if ($values === []) {
            return;
        }
        $isDescending = $direction === SortDirection::Descending;
        $places = implode(' ', array_map(fn (int $at): string => 'when ? then '.($isDescending ? -$at : $at), array_keys($values)));
        $query->orderBy(new Sql("case when {$sql} is null then ".(count($values) + 1)." else case {$sql} {$places} else ".count($values).' end end'))
            ->getQuery()->addBinding($values, 'order');
    }

    /**
     * Orders two texts that the engine's collation reads alike.
     *
     * @template TModel of Model
     *
     * @param  Builder<TModel>  $query
     */
    public static function orderExactly(Builder $query, string $sql, SortDirection $direction): void
    {
        $query->orderBy(new Sql(match (self::engine($query)) {
            'mysql', 'mariadb' => "cast({$sql} as binary)",
            default => $sql,
        }), $direction);
    }

    /**
     * The minute, the hour, the day, the month or the year of the column `halogen_at`, as `Y-m-d H:i` writes it up to there.
     * A week reads as its days, since the engines disagree on its first one.
     *
     * @template TModel of Model
     *
     * @param  Builder<TModel>  $query
     * @return literal-string
     */
    public static function bucket(Builder $query, Interval $interval): string
    {
        [$pgsql, $sqlite, $mysql] = match ($interval) {
            Interval::Minute => ["to_char(halogen_at, 'YYYY-MM-DD HH24:MI')", "strftime('%Y-%m-%d %H:%M', halogen_at)", "date_format(halogen_at, '%Y-%m-%d %H:%i')"],
            Interval::Hour => ["to_char(halogen_at, 'YYYY-MM-DD HH24')", "strftime('%Y-%m-%d %H', halogen_at)", "date_format(halogen_at, '%Y-%m-%d %H')"],
            Interval::Day, Interval::Week => ["to_char(halogen_at, 'YYYY-MM-DD')", "strftime('%Y-%m-%d', halogen_at)", "date_format(halogen_at, '%Y-%m-%d')"],
            Interval::Month => ["to_char(halogen_at, 'YYYY-MM')", "strftime('%Y-%m', halogen_at)", "date_format(halogen_at, '%Y-%m')"],
            Interval::Year => ["to_char(halogen_at, 'YYYY')", "strftime('%Y', halogen_at)", "date_format(halogen_at, '%Y')"],
        };

        return match (self::engine($query)) {
            'pgsql' => $pgsql,
            'sqlite' => $sqlite,
            'mysql', 'mariadb' => $mysql,
            default => throw new LogicException('A trend groups its rows on PostgreSQL, MySQL, MariaDB or SQLite.'),
        };
    }

    /**
     * @template TModel of Model
     *
     * @param  Builder<TModel>  $query
     */
    private static function engine(Builder $query): string
    {
        $connection = $query->getModel()->getConnection();

        return match ($connection->getDriverName()) {
            'pgsql' => 'pgsql',
            'sqlite' => 'sqlite',
            // The `mysql` driver speaks to MariaDB too.
            'mysql', 'mariadb' => $connection instanceof MySqlConnection && $connection->isMaria() ? 'mariadb' : 'mysql',
            default => 'other',
        };
    }
}
