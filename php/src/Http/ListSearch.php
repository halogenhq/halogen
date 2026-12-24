<?php

declare(strict_types=1);

namespace Halogen\Http;

use Halogen\Eloquent\Column as ModelColumn;
use Halogen\Eloquent\Conditions;
use Halogen\Eloquent\Dialect;
use Halogen\Eloquent\RelatedColumn;
use Halogen\Eloquent\Trash;
use Halogen\Eloquent\ValueKind;
use Halogen\Resource;
use Halogen\Schema\SearchMode;
use Halogen\Tenancy\TenantOwnership;
use Illuminate\Database\Eloquent\Builder;
use Illuminate\Database\Eloquent\Model;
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
     * @return Builder<Model>
     */
    public static function within(Resource $resource, Builder $query, array $columns, array $words, bool $byTrigrams = false): Builder
    {
        foreach ($words as $word) {
            $query->where(function (Builder $query) use ($resource, $columns, $word, $byTrigrams): void {
                foreach ($columns as $column) {
                    self::orContains($resource, $query, $column, $word, $byTrigrams);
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
        // The index alone finds all the words at once. Beside other columns, each word may be in either.
        foreach ($others === [] ? array_filter([$found]) : array_map(fn (string $word): array => [$word], $found) as $group) {
            $this->query->where(function (Builder $query) use ($index, $declared, $group, $others, $found): void {
                Dialect::whereFullText($query, $index, $group, $declared->searchLanguage, $declared->searchVector?->name(), $others === [] ? [] : $found);
                foreach ($others as $column) {
                    self::orContains($this->resource, $query, $column, $group[0]);
                }
            });
        }
        $this->contains($unindexed, $this->searched);
    }

    /**
     * @param  list<string>  $words
     * @param  list<ModelColumn<Model, mixed>|RelatedColumn<*, mixed>>  $columns
     */
    private function contains(array $words, array $columns): void
    {
        self::within($this->resource, $this->query, $columns, $words, $this->table->searchMode === SearchMode::Trigram);
    }

    /** @return list<string> */
    private function words(string $search): array
    {
        return $this->table->declared->splitsSearch ? self::terms($search) : [$search];
    }

    /**
     * @param  \Halogen\Resource<*>  $resource
     * @param  Builder<Model>  $query
     * @param  ModelColumn<Model, mixed>|RelatedColumn<*, mixed>  $column
     */
    private static function orContains(Resource $resource, Builder $query, ModelColumn|RelatedColumn $column, string $word, bool $byTrigrams = false): void
    {
        if (! $column instanceof RelatedColumn) {
            $column->isExact ? Dialect::whereContainsExactly($query, $column->name(), $word, 'or') : Dialect::whereContains($query, $column->name(), $word, 'or', byTrigrams: $byTrigrams && self::indexed([$column]) !== []);

            return;
        }
        $query->orWhereHas(Trash::relation($query, $column->relation()), function (Builder $related) use ($resource, $column, $word): void {
            /** @var Builder<Model> $related */
            app(TenantOwnership::class)->scopeRelated($resource, $related);
            $column->isExact ? Dialect::whereContainsExactly($related, $column->name(), $word) : Dialect::whereContains($related, $column->name(), $word);
        });
    }
}
