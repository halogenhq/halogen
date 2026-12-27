<?php

declare(strict_types=1);

namespace Halogen\Http;

use Closure;
use Halogen\Eloquent\Column as ModelColumn;
use Halogen\Eloquent\Conditions;
use Halogen\Eloquent\Dialect;
use Halogen\Eloquent\RelatedColumn;
use Halogen\Eloquent\Trash;
use Halogen\Eloquent\ValueKind;
use Halogen\Resource;
use Halogen\Schema\SearchMode;
use Halogen\Table\Column;
use Halogen\Table\Table;
use Halogen\Tenancy\TenantOwnership;
use Illuminate\Database\Eloquent\Builder;
use Illuminate\Database\Eloquent\Model;
use Illuminate\Database\Query\Builder as Query;
use Illuminate\Support\Facades\Auth;

/**
 * Keeps the records that a list's search finds.
 *
 * @internal
 */
final readonly class ListSearch
{
    // Past these, the search is one phrase.
    private const int MAX_TERMS = 50;

    /**
     * @param  \Halogen\Resource<Model>  $resource
     * @param  Builder<Model>  $query
     * @param  list<ModelColumn<Model, mixed>|RelatedColumn<*, mixed>>  $searched
     */
    private function __construct(private Resource $resource, private Builder $query, private ListTable $table, private array $searched) {}

    /**
     * @param  \Halogen\Resource<Model>  $resource
     * @param  Builder<Model>  $query
     */
    public static function keep(Resource $resource, Builder $query, ListTable $table, ListQuery $asked): void
    {
        $search = new self($resource, $query, $table, $table->searchedIn($asked->locale));
        if ($asked->search !== null) {
            $search->whole($asked->search);
        }
        foreach ($asked->searchColumns as $name => $one) {
            $search->contains($search->words($one), $table->searchedAlone($name, $asked->locale));
        }
    }

    /**
     * Keeps the records that hold each word in one of the columns.
     *
     * @param  \Halogen\Resource<*>  $resource
     * @param  Builder<Model>  $query
     * @param  list<ModelColumn<Model, mixed>|RelatedColumn<*, mixed>>  $columns
     * @param  array<string>  $words
     * @param  list<string>  $inTrigrams  The model's columns that have a trigram index.
     * @return Builder<Model>
     */
    public static function within(Resource $resource, Builder $query, array $columns, array $words, array $inTrigrams = []): Builder
    {
        // An index of each table finds the word, and no index an or across the tables.
        $isAcrossTables = $inTrigrams !== [] && array_any($columns, fn (ModelColumn|RelatedColumn $column): bool => $column instanceof RelatedColumn) && Dialect::hasTrigrams($query->getModel());
        foreach ($words as $word) {
            if ($isAcrossTables) {
                self::keepAny($query, self::ways($resource, $columns, $word, $inTrigrams));

                continue;
            }
            $query->where(function (Builder $query) use ($resource, $columns, $word, $inTrigrams): void {
                foreach ($columns as $column) {
                    self::orContains($resource, $query, $column, $word, $inTrigrams);
                }
            });
        }

        return $query;
    }

    /**
     * The searched columns that one full-text index covers: those of the model that hold text, and in one language.
     *
     * @param  list<ModelColumn<Model, mixed>|RelatedColumn<*, mixed>>  $searched
     * @return list<string>
     */
    public static function indexed(array $searched): array
    {
        $texts = array_filter($searched, fn (ModelColumn|RelatedColumn $column): bool => $column instanceof ModelColumn && ! $column->isExact && ! str_contains($column->name(), '->') && in_array(ValueKind::ofCast((string) $column->cast()), [null, ValueKind::Text], true));

        return array_values(array_unique(array_map(fn (ModelColumn|RelatedColumn $column): string => $column->name(), $texts)));
    }

    /**
     * The model's columns that a table in trigram mode searches, each through an index of its own.
     *
     * @return list<string>
     */
    public static function inTrigrams(Table $table): array
    {
        return $table->searchMode === SearchMode::Trigram
            ? self::indexed(array_merge($table->searchable, ...array_map(fn (Column $column): array => $column->searchColumns(), $table->columns)))
            : [];
    }

    /**
     * The words of a search, where a quoted phrase is one.
     *
     * @return list<string>
     */
    public static function terms(string $search): array
    {
        preg_match_all('/(?:"[^"]*(?:"|$)|[^\s"]+)+/u', $search, $found);
        $terms = array_values(array_filter(array_map(fn (string $term): string => trim(str_replace('"', '', $term)), $found[0]), fn (string $term): bool => $term !== ''));

        return count($terms) > self::MAX_TERMS ? [$search] : $terms;
    }

    private function whole(string $search): void
    {
        $declared = $this->table->declared;
        $using = $this->table->isSearchedUsing ? $declared->searchedUsing : null;
        if ($using !== null) {
            $user = Auth::user();
            // A guest finds nothing through a closure that takes the user.
            $user === null ? $this->query->whereRaw('1 = 0') : $this->query->where(function (Builder $query) use ($using, $search, $user): void {
                $using($query, $search, $user);
            });

            return;
        }
        if ($this->table->searchMode === SearchMode::Engine && $declared->searchEngine !== null) {
            $model = $this->query->getModel();
            $keys = app(EngineKeys::class)->of($declared->searchEngine, $search);
            $this->query->whereIn($model->getQualifiedKeyName(), array_filter($keys, fn (int|string $key): bool => Conditions::takesKey($model, $model->getKeyName(), $key)));

            return;
        }
        $this->table->searchMode === SearchMode::FullText ? $this->fullText($this->words($search)) : $this->contains($this->words($search), $this->searched);
    }

    /** @param list<string> $words */
    private function fullText(array $words): void
    {
        $index = self::indexed($this->searched);
        $others = array_values(array_filter($this->searched, fn (ModelColumn|RelatedColumn $column): bool => $column instanceof RelatedColumn || ! in_array($column->name(), $index, true)));
        $declared = $this->table->declared;
        [$found, $unindexed] = Dialect::fullTextWords($this->query, $words);
        $inIndex = fn (array $words): Closure => function (Builder $query) use ($index, $declared, $words): void {
            /** @var list<string> $words */
            Dialect::whereFullText($query, $index, $words, $declared->searchLanguage, $declared->searchVector?->name());
        };
        // The index alone finds all the words at once. Beside other columns, each word may be in either.
        if ($others === [] && $found !== []) {
            $this->query->where($inIndex($found));
        }
        foreach ($others === [] ? [] : Dialect::withoutStopWords($this->query, $found, $declared->searchLanguage) as $word) {
            self::keepAny($this->query, [$inIndex([$word]), ...self::ways($this->resource, $others, $word)]);
        }
        $this->contains($unindexed, $this->searched);
    }

    /**
     * @param  list<string>  $words
     * @param  list<ModelColumn<Model, mixed>|RelatedColumn<*, mixed>>  $columns
     */
    private function contains(array $words, array $columns): void
    {
        self::within($this->resource, $this->query, $columns, $words, $this->table->searchMode === SearchMode::Trigram ? self::inTrigrams($this->table->declared) : []);
    }

    /**
     * The ways that a record has the word: in a column of its own, or in one of a related record.
     *
     * @param  \Halogen\Resource<*>  $resource
     * @param  list<ModelColumn<Model, mixed>|RelatedColumn<*, mixed>>  $columns
     * @param  list<string>  $inTrigrams
     * @return list<Closure(Builder<Model>): void>
     */
    private static function ways(Resource $resource, array $columns, string $word, array $inTrigrams = []): array
    {
        // No index finds a part of an integer, and no integer holds a letter.
        $mayBeInteger = preg_match('/^[\d-]+$/D', $word) === 1;
        $own = array_values(array_filter($columns, fn (ModelColumn|RelatedColumn $column): bool => $column instanceof ModelColumn && ($mayBeInteger || ! in_array($column->cast(), ['int', 'integer'], true))));
        $related = array_values(array_filter($columns, fn (ModelColumn|RelatedColumn $column): bool => $column instanceof RelatedColumn));

        return array_map(fn (array $columns): Closure => function (Builder $query) use ($resource, $columns, $word, $inTrigrams): void {
            foreach ($columns as $column) {
                self::orContains($resource, $query, $column, $word, $inTrigrams);
            }
        }, array_values(array_filter([$own, ...array_map(fn (ModelColumn|RelatedColumn $column): array => [$column], $related)])));
    }

    /**
     * Keeps the records that one of the ways finds. No engine reads an index for each side of an or, where each query of a
     * union reads its own. The union is a table of the subquery, since MySQL joins the keys of a single select alone.
     *
     * @param  Builder<Model>  $query
     * @param  list<Closure(Builder<Model>): void>  $ways
     */
    private static function keepAny(Builder $query, array $ways): void
    {
        if (count($ways) < 2) {
            $ways === [] ? $query->whereRaw('1 = 0') : $query->where($ways[0]);

            return;
        }
        $model = $query->getModel();
        $found = array_map(function (Closure $way) use ($model): Query {
            $keys = $model->newModelQuery()->select("{$model->getQualifiedKeyName()} as halogen_key");
            $way($keys);

            return $keys->toBase();
        }, $ways);
        $union = array_shift($found);
        foreach ($found as $keys) {
            $union->union($keys);
        }
        $query->whereIn($model->getQualifiedKeyName(), $model->getConnection()->query()->fromSub($union, 'halogen_found')->select('halogen_found.halogen_key'));
    }

    /** @return list<string> */
    private function words(string $search): array
    {
        return self::wordsOf($this->table->declared, $search);
    }

    /** @return list<string> */
    public static function wordsOf(Table $table, string $search): array
    {
        return $table->splitsSearch ? self::terms($search) : [$search];
    }

    /**
     * @param  \Halogen\Resource<*>  $resource
     * @param  Builder<Model>  $query
     * @param  ModelColumn<Model, mixed>|RelatedColumn<*, mixed>  $column
     * @param  list<string>  $inTrigrams
     */
    private static function orContains(Resource $resource, Builder $query, ModelColumn|RelatedColumn $column, string $word, array $inTrigrams = []): void
    {
        if (! $column instanceof RelatedColumn) {
            $column->isExact ? Dialect::whereContainsExactly($query, $column->name(), $word, 'or') : Dialect::whereContains($query, $column->name(), $word, 'or', byTrigrams: in_array($column->name(), $inTrigrams, true));

            return;
        }
        $query->orWhereHas(Trash::relation($query, $column->relation()), function (Builder $related) use ($resource, $column, $word): void {
            /** @var Builder<Model> $related */
            app(TenantOwnership::class)->scopeRelated($resource, $related);
            $column->isExact ? Dialect::whereContainsExactly($related, $column->name(), $word) : Dialect::whereContains($related, $column->name(), $word);
        });
    }
}
