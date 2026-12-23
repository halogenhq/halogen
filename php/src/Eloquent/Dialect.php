<?php

declare(strict_types=1);

namespace Halogen\Eloquent;

use Illuminate\Database\Eloquent\Builder;
use Illuminate\Database\Eloquent\Model;
use Illuminate\Database\MySqlConnection;
use SortDirection;

/**
 * The SQL of a search and of a sort, by the engine of the query's connection.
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
        $text = $query->getQuery()->getGrammar()->wrap($query->qualifyColumn($column));
        $like = match (self::engine($query)) {
            'pgsql' => "unaccent(cast({$text} as text)) ilike unaccent(?)",
            'mysql' => "convert({$text} using utf8mb4) collate utf8mb4_0900_ai_ci like ?",
            'mariadb' => "convert({$text} using utf8mb4) collate utf8mb4_uca1400_ai_ci like ?",
            default => "{$text} like ?",
        };
        $pattern = '%'.strtr($term, [self::ESCAPE => self::ESCAPE.self::ESCAPE, '%' => self::ESCAPE.'%', '_' => self::ESCAPE.'_']).'%';

        $query->whereRaw(new Sql($like." escape '".self::ESCAPE."'"), [$pattern], $boolean);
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
        $query->orderBy(new Sql(self::caseless($query, $sql)), $direction)->getQuery()->addBinding($bindings, 'order');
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
