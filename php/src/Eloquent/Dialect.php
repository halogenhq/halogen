<?php

declare(strict_types=1);

namespace Halogen\Eloquent;

use Halogen\Schema\Interval;
use Halogen\Table\Collation;
use Halogen\Table\Nulls;
use Halogen\Table\Ordering;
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
    // `INFORMATION_SCHEMA.INNODB_FT_DEFAULT_STOPWORD`, which a search can't require.
    private const array INNODB_STOPWORDS = [
        'a', 'about', 'an', 'are', 'as', 'at', 'be', 'by', 'com', 'de', 'en', 'for', 'from', 'how', 'i', 'in', 'is', 'it', 'la', 'of', 'on', 'or', 'that', 'the', 'this', 'to', 'was', 'what', 'when', 'where', 'who', 'will', 'with', 'und', 'www',
    ];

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
    public static function whereContains(Builder $query, string $column, string $term, string $boolean = 'and', bool $byTrigrams = false): void
    {
        self::whereLike($query, $column, $term, $boolean, byTrigrams: $byTrigrams);
    }

    /**
     * As `whereContains()`, where the text starts with the term, or ends with it.
     *
     * @template TModel of Model
     *
     * @param  Builder<TModel>  $query
     */
    public static function whereLike(Builder $query, string $column, string $term, string $boolean = 'and', bool $startsWith = false, bool $endsWith = false, bool $byTrigrams = false): void
    {
        [$like, $pattern] = self::like($query, $column, $term, $startsWith, $endsWith, $byTrigrams);
        $query->whereRaw(new Sql($like), [$pattern], $boolean);
    }

    /**
     * The condition of `whereLike()`, with the pattern that it binds.
     *
     * @template TModel of Model
     *
     * @param  Builder<TModel>  $query
     * @return array{string, string}
     */
    public static function like(Builder $query, string $column, string $term, bool $startsWith = false, bool $endsWith = false, bool $byTrigrams = false): array
    {
        $text = $query->getQuery()->getGrammar()->wrap($query->qualifyColumn($column));
        $engine = self::engine($query);
        $fold = $engine === 'sqlite' ? SearchFolding::on($query->getModel()->getConnection()) : null;
        $like = match ($engine) {
            // An index holds no `unaccent()`, which PostgreSQL has as stable. The host's migration wraps it in an immutable one.
            'pgsql' => $byTrigrams ? "immutable_unaccent({$text}) ilike immutable_unaccent(?)" : "unaccent(cast({$text} as text)) ilike unaccent(?)",
            'mysql' => "convert({$text} using utf8mb4) collate utf8mb4_0900_ai_ci like ?",
            'mariadb' => "convert({$text} using utf8mb4) collate utf8mb4_uca1400_ai_ci like ?",
            default => $fold === null ? "{$text} like ?" : "{$fold}({$text}) like ?",
        };
        $term = $fold === null ? self::composed($term) : SearchFolding::fold($term);
        $pattern = ($startsWith ? '' : '%').self::escaped($term).($endsWith ? '' : '%');

        return [$like." escape '".self::ESCAPE."'", $pattern];
    }

    /**
     * Keeps the rows whose column contains the term as it is written.
     *
     * @template TModel of Model
     *
     * @param  Builder<TModel>  $query
     */
    public static function whereContainsExactly(Builder $query, string $column, string $term, string $boolean = 'and'): void
    {
        [$like, $pattern] = self::likeExactly($query, $column, $term);
        $query->whereRaw(new Sql($like), [$pattern], $boolean);
    }

    /**
     * As `like()`, where the text holds the term as it is written.
     *
     * @template TModel of Model
     *
     * @param  Builder<TModel>  $query
     * @return array{string, string}
     */
    public static function likeExactly(Builder $query, string $column, string $term, bool $startsWith = false, bool $endsWith = false): array
    {
        $text = $query->getQuery()->getGrammar()->wrap($query->qualifyColumn($column));
        $engine = self::engine($query);
        if ($engine === 'sqlite') {
            // Its `like` leaves the case of ASCII letters aside.
            return [match (true) {
                $startsWith && $endsWith => "cast({$text} as text) = ? collate binary",
                $startsWith => "instr({$text}, ?) = 1",
                default => "instr({$text}, ?) > 0",
            }, $term];
        }
        $like = match ($engine) {
            'pgsql' => "cast({$text} as text) like ?",
            'mysql', 'mariadb' => "convert({$text} using utf8mb4) collate utf8mb4_bin like ?",
            default => "{$text} like ?",
        };

        return [$like." escape '".self::ESCAPE."'", ($startsWith ? '' : '%').self::escaped($term).($endsWith ? '' : '%')];
    }

    /** A term whose letters and marks are one character, as text is stored and as an index or a `like` of MySQL compares it. */
    public static function composed(string $term): string
    {
        $composed = Normalizer::normalize($term);

        return is_string($composed) ? $composed : $term;
    }

    public static function hasFullText(Model $model): bool
    {
        return in_array(self::engine($model->newQuery()), ['pgsql', 'mysql', 'mariadb'], true);
    }

    /** Whether a null in one column hides the record from an index over several. */
    public static function losesNulls(Model $model): bool
    {
        return self::engine($model->newQuery()) === 'pgsql';
    }

    /**
     * The words that a full-text index finds, and those that it holds none of, which the text has to contain instead.
     *
     * @template TModel of Model
     *
     * @param  Builder<TModel>  $query
     * @param  list<string>  $words
     * @return array{list<string>, list<string>}
     */
    public static function fullTextWords(Builder $query, array $words): array
    {
        $words = array_map(self::composed(...), $words);
        if (self::engine($query) === 'pgsql') {
            return [$words, []];
        }
        $parts = fn (string $word): array => preg_split('/[^\\p{L}\\p{N}_]+/u', mb_strtolower($word), flags: PREG_SPLIT_NO_EMPTY) ?: [];
        $isStopped = fn (string $part): bool => in_array($part, self::INNODB_STOPWORDS, true);
        $found = array_values(array_filter($words, fn (string $word): bool => array_any($parts($word), fn (string $part): bool => mb_strlen($part) >= 3 && mb_strlen($part) <= 84 && ! $isStopped($part))));
        $left = array_values(array_diff($words, $found));
        $unindexed = array_values(array_filter($left, fn (string $word): bool => $parts($word) === [] || ! array_all($parts($word), $isStopped)));

        // Beside other words, one that says nothing is left out, as PostgreSQL does.
        return [$found, $found === [] && $unindexed === [] ? $left : $unindexed];
    }

    /**
     * Keeps the rows that hold each of the words, by the index that `fullText()` of a migration creates.
     *
     * @template TModel of Model
     *
     * @param  Builder<TModel>  $query
     * @param  list<string>  $columns  Those of the index, in its order.
     * @param  list<string>  $words  Those that the index finds.
     * @param  string|null  $vector  The column that keeps PostgreSQL's `tsvector` of the others.
     */
    public static function whereFullText(Builder $query, array $columns, array $words, ?string $language, ?string $vector): void
    {
        [$document, $search, $terms] = self::fullText($query, $columns, $words, $language, $vector);
        $query->whereRaw(new Sql($document.(self::engine($query) === 'pgsql' ? ' @@ ' : ' ').$search), [$terms]);
    }

    /**
     * The words but those that PostgreSQL's language leaves out of its index, or all where it leaves out each.
     *
     * @template TModel of Model
     *
     * @param  Builder<TModel>  $query
     * @param  list<string>  $words
     * @return list<string>
     */
    public static function withoutStopWords(Builder $query, array $words, ?string $language): array
    {
        if (count($words) < 2 || self::engine($query) !== 'pgsql') {
            return $words;
        }
        $language ??= 'english';
        $nodes = $query->getModel()->getConnection()->query();
        foreach ($words as $at => $word) {
            $nodes->addSelect(new Sql("numnode(websearch_to_tsquery('{$language}', ?)) as word_{$at}"))->addBinding('"'.$word.'"', 'select');
        }
        $counts = (array) $nodes->first();
        $kept = array_values(array_filter($words, fn (int $at): bool => (int) (is_numeric($counts["word_{$at}"] ?? null) ? $counts["word_{$at}"] : 0) > 0, ARRAY_FILTER_USE_KEY));

        return $kept === [] ? $words : $kept;
    }

    /** Whether an index of trigrams finds a part of a text. */
    public static function hasTrigrams(Model $model): bool
    {
        return self::engine($model->newQuery()) === 'pgsql';
    }

    /**
     * @template TModel of Model
     *
     * @param  Builder<TModel>  $query
     * @param  list<string>  $columns
     * @param  list<string>  $words
     */
    public static function orderByRelevance(Builder $query, array $columns, array $words, ?string $language, ?string $vector): void
    {
        if ($words === []) {
            return;
        }
        [$document, $search, $terms] = self::fullText($query, $columns, $words, $language, $vector);
        $score = self::engine($query) === 'pgsql' ? "coalesce(ts_rank({$document}, {$search}), 0)" : "{$document} {$search}";
        $query->orderBy(new Sql($score), SortDirection::Descending)->getQuery()->addBinding([$terms], 'order');
    }

    /**
     * What a full-text search reads, how it searches, and the words that it takes.
     *
     * @template TModel of Model
     *
     * @param  Builder<TModel>  $query
     * @param  list<string>  $columns
     * @param  list<string>  $words
     * @return array{string, string, string}
     */
    private static function fullText(Builder $query, array $columns, array $words, ?string $language, ?string $vector): array
    {
        $names = array_map(fn (string $column): string => $query->getQuery()->getGrammar()->wrap($query->qualifyColumn($column)), $vector !== null && self::engine($query) === 'pgsql' ? [$vector] : $columns);
        $quoted = array_map(fn (string $word): string => '"'.$word.'"', $words);
        if (self::engine($query) !== 'pgsql') {
            return ['match ('.implode(', ', $names).')', 'against (? in boolean mode)', implode(' ', array_map(fn (string $word): string => "+{$word}", $quoted))];
        }
        $language ??= 'english';
        $document = $vector === null ? implode(' || ', array_map(fn (string $name): string => "to_tsvector('{$language}', {$name})", $names)) : $names[0];

        return ["({$document})", "websearch_to_tsquery('{$language}', ?)", implode(' ', $quoted)];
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
     * Orders by a column of the model, with the rows without a value last in both directions and the case of text aside
     * unless the ordering says so, and in a way that an index of the column serves.
     *
     * @template TModel of Model
     *
     * @param  Builder<TModel>  $query
     */
    public static function orderBy(Builder $query, string $column, SortDirection $direction, Ordering $ordering = new Ordering): void
    {
        $model = $query->getModel();
        $sql = self::comparable($query, $column);
        // MySQL alone finds the index behind the nulls of a column that takes none.
        if (self::engine($query) === 'mysql' || TableColumns::takesNull($model, $column)) {
            self::placeNulls($query, $sql, $direction, $ordering->nulls);
        }
        $isText = str_contains($column, '->') || ($ordering->collation === Collation::Binary || self::engine($query) === 'sqlite') && TableColumns::isText($model, $column);
        $query->orderBy(new Sql($isText ? self::collated($query, $sql, $ordering->collation) : $sql), $direction);
    }

    /**
     * Orders by the SQL of a value, as `orderBy()` does.
     *
     * @template TModel of Model
     *
     * @param  Builder<TModel>  $query
     * @param  list<mixed>  $bindings
     */
    public static function orderByValue(Builder $query, string $sql, SortDirection $direction, array $bindings = [], Ordering $ordering = new Ordering, bool $isNullable = true): void
    {
        $value = self::collated($query, $sql, $ordering->collation);
        // The value may be a subquery, which an order of its own for the nulls would run a second time.
        if ($isNullable && self::namesNulls($query) && self::putsNullsFirst($query, $direction) !== ($ordering->nulls === Nulls::First)) {
            $order = new Sql($value.($direction === SortDirection::Descending ? ' desc' : ' asc').($ordering->nulls === Nulls::First ? ' nulls first' : ' nulls last'));
            // As orderByRaw keeps it, whose own type takes a literal alone.
            $query->getQuery()->orders[] = ['type' => 'Raw', 'sql' => $order];
            $query->getQuery()->addBinding($bindings, 'order');

            return;
        }
        if ($isNullable) {
            self::placeNulls($query, $sql, $direction, $ordering->nulls, $bindings);
        }
        $query->orderBy(new Sql($value), $direction)->getQuery()->addBinding($bindings, 'order');
    }

    /**
     * The value of a column as text, such as a key to find in a column that keeps the keys of any model.
     *
     * @template TModel of Model
     *
     * @param  Builder<TModel>  $query
     */
    public static function text(Builder $query, string $column): Sql
    {
        $sql = $query->getQuery()->getGrammar()->wrap($query->qualifyColumn($column));

        return new Sql(in_array(self::engine($query), ['mysql', 'mariadb'], true) ? "cast({$sql} as char)" : "cast({$sql} as text)");
    }

    /**
     * The SQL of a column to order by or to compare. The text at a JSON path has a binary collation on MySQL and MariaDB, and
     * takes the connection's as a column of its own would.
     *
     * @template TModel of Model
     *
     * @param  Builder<TModel>  $query
     */
    public static function comparable(Builder $query, string $column): string
    {
        $sql = $query->getQuery()->getGrammar()->wrap($query->qualifyColumn($column));
        if (! str_contains($column, '->') || ! in_array(self::engine($query), ['mysql', 'mariadb'], true)) {
            return $sql;
        }
        $config = $query->getModel()->getConnection()->getConfig();
        $config = is_array($config) ? $config : [];
        [$charset, $collation] = [$config['charset'] ?? null, $config['collation'] ?? null];

        return "convert({$sql} using ".(is_string($charset) ? $charset : 'utf8mb4').') collate '.(is_string($collation) ? $collation : 'utf8mb4_unicode_ci');
    }

    /**
     * A value to order by, whose case the collation of the other engines leaves aside itself.
     *
     * @template TModel of Model
     *
     * @param  Builder<TModel>  $query
     */
    public static function collated(Builder $query, string $sql, Collation $collation): string
    {
        $isBinary = $collation === Collation::Binary;

        return match (self::engine($query)) {
            'sqlite' => $sql.($isBinary ? ' collate binary' : ' collate nocase'),
            'pgsql' => $isBinary ? "{$sql} collate \"C\"" : $sql,
            'mysql', 'mariadb' => $isBinary ? "convert({$sql} using utf8mb4) collate utf8mb4_bin" : $sql,
            default => $sql,
        };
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
     * Orders the rows without a value apart, where the engine puts them on the other end itself.
     *
     * @template TModel of Model
     *
     * @param  Builder<TModel>  $query
     * @param  list<mixed>  $bindings
     */
    private static function placeNulls(Builder $query, string $sql, SortDirection $direction, Nulls $nulls, array $bindings = []): void
    {
        if (self::putsNullsFirst($query, $direction) !== ($nulls === Nulls::First)) {
            $query->orderBy(new Sql("{$sql} is null"), $nulls === Nulls::First ? 'desc' : 'asc')->getQuery()->addBinding($bindings, 'order');
        }
    }

    /** Whether `orderBy()` orders the rows without a value apart from the others, which an index holds as an expression. */
    public static function placesNulls(Model $model, string $column, SortDirection $direction): bool
    {
        return TableColumns::takesNull($model, $column) && self::putsNullsFirst($model->newQuery(), $direction);
    }

    private static function escaped(string $term): string
    {
        return strtr($term, [self::ESCAPE => self::ESCAPE.self::ESCAPE, '%' => self::ESCAPE.'%', '_' => self::ESCAPE.'_']);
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
     * Whether the engine takes `nulls first` and `nulls last`. Laravel runs on SQLite 3.26, which doesn't.
     *
     * @template TModel of Model
     *
     * @param  Builder<TModel>  $query
     */
    private static function namesNulls(Builder $query): bool
    {
        return match (self::engine($query)) {
            'pgsql' => true,
            'sqlite' => version_compare($query->getModel()->getConnection()->getServerVersion(), '3.30', '>='),
            default => false,
        };
    }

    /**
     * @template TModel of Model
     *
     * @param  Builder<TModel>  $query
     */
    public static function engine(Builder $query): string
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
