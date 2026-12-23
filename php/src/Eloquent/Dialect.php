<?php

declare(strict_types=1);

namespace Halogen\Eloquent;

use Halogen\Schema\Interval;
use Illuminate\Database\Eloquent\Builder;
use Illuminate\Database\Eloquent\Model;
use Illuminate\Database\MySqlConnection;
use LogicException;
use Normalizer;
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
     * extension.
     *
     * @template TModel of Model
     *
     * @param  Builder<TModel>  $query
     */
    public static function whereContains(Builder $query, string $column, string $term, string $boolean = 'and'): void
    {
        $text = $query->getQuery()->getGrammar()->wrap($query->qualifyColumn($column));
        $engine = self::engine($query);
        $fold = $engine === 'sqlite' ? SearchFolding::on($query->getModel()->getConnection()) : null;
        $like = match ($engine) {
            'pgsql' => "unaccent(cast({$text} as text)) ilike unaccent(?)",
            'mysql' => "convert({$text} using utf8mb4) collate utf8mb4_0900_ai_ci like ?",
            'mariadb' => "convert({$text} using utf8mb4) collate utf8mb4_uca1400_ai_ci like ?",
            default => $fold === null ? "{$text} like ?" : "{$fold}({$text}) like ?",
        };
        // A `like` of MySQL compares character by character, so a letter and its mark must come as one.
        $composed = Normalizer::normalize($term);
        $term = $fold === null ? (is_string($composed) ? $composed : $term) : SearchFolding::fold($term);
        $pattern = '%'.strtr($term, [self::ESCAPE => self::ESCAPE.self::ESCAPE, '%' => self::ESCAPE.'%', '_' => self::ESCAPE.'_']).'%';

        $query->whereRaw(new Sql($like." escape '".self::ESCAPE."'"), [$pattern], $boolean);
    }

    /**
     * Orders by a column of the model, with the rows without a value last in both directions and the case of text aside,
     * and in a way that an index of the column serves.
     *
     * @template TModel of Model
     *
     * @param  Builder<TModel>  $query
     */
    public static function orderBy(Builder $query, string $column, SortDirection $direction): void
    {
        $model = $query->getModel();
        $sql = $query->getQuery()->getGrammar()->wrap($query->qualifyColumn($column));
        // MySQL alone finds the index behind the nulls of a column that takes none.
        if (self::putsNullsFirst($query, $direction) && (self::engine($query) === 'mysql' || TableColumns::takesNull($model, $column))) {
            $query->orderBy(new Sql("{$sql} is null"));
        }
        $isText = self::engine($query) === 'sqlite' && TableColumns::isText($model, $column);
        $query->orderBy(new Sql($isText ? self::caseless($query, $sql) : $sql), $direction);
    }

    /**
     * Orders by the SQL of a value, as `orderBy()` does.
     *
     * @template TModel of Model
     *
     * @param  Builder<TModel>  $query
     * @param  list<mixed>  $bindings
     */
    public static function orderByValue(Builder $query, string $sql, SortDirection $direction, array $bindings = []): void
    {
        if (self::putsNullsFirst($query, $direction)) {
            $query->orderBy(new Sql("{$sql} is null"))->getQuery()->addBinding($bindings, 'order');
        }
        $query->orderBy(new Sql(self::caseless($query, $sql)), $direction)->getQuery()->addBinding($bindings, 'order');
    }

    /**
     * Orders by what the query selects under a name, which PostgreSQL takes in no expression.
     *
     * @template TModel of Model
     *
     * @param  Builder<TModel>  $query
     */
    public static function orderByName(Builder $query, string $name, SortDirection $direction): void
    {
        $sql = $query->getQuery()->getGrammar()->wrap($name);
        if (self::engine($query) === 'pgsql') {
            // The builder writes a direction and no place for the nulls, so the level that has one comes before its own.
            $query->orderBy(new Sql($direction === SortDirection::Descending ? "{$sql} desc nulls last, {$sql}" : $sql), $direction);
        } else {
            self::orderByValue($query, $sql, $direction);
        }
    }

    /**
     * A value to order by, whose case the collation of the other engines leaves aside itself.
     *
     * @template TModel of Model
     *
     * @param  Builder<TModel>  $query
     */
    public static function caseless(Builder $query, string $sql): string
    {
        return self::engine($query) === 'sqlite' ? "{$sql} collate nocase" : $sql;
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
     * PostgreSQL's own order puts the nulls first going down, and the other engines' going up.
     *
     * @template TModel of Model
     *
     * @param  Builder<TModel>  $query
     */
    private static function putsNullsFirst(Builder $query, SortDirection $direction): bool
    {
        return ($direction === SortDirection::Descending) === (self::engine($query) === 'pgsql');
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
