<?php

declare(strict_types=1);

namespace Halogen\Http;

use Halogen\Eloquent\Aggregate;
use Halogen\Eloquent\Column as ModelColumn;
use Halogen\Eloquent\RelatedColumn;
use Halogen\I18n\Translations;
use Halogen\Resource;
use Halogen\Schema\SortLevel;
use Halogen\Table\Column;
use Halogen\Table\Filter;
use Halogen\Table\Sort;
use Halogen\Table\Tab;
use Halogen\Table\Table;
use Halogen\Table\TextColumn;
use Illuminate\Database\Eloquent\Model;

/**
 * A resource's table as the user sees it. What it withholds from them can't be searched, sorted or filtered by.
 *
 * @internal
 */
final readonly class ListTable
{
    /**
     * @param  list<Column>  $columns
     * @param  list<Filter>  $filters
     * @param  list<Tab>  $tabs
     * @param  list<ModelColumn<Model, mixed>|RelatedColumn<*, mixed>>  $searched
     * @param  list<string>|null  $searchLabels  Where the search looks in a column that the list doesn't mark.
     * @param  list<Sort>  $defaultSort
     */
    public function __construct(
        public Table $declared,
        public array $columns,
        public array $filters,
        public array $tabs,
        public array $searched,
        public ?array $searchLabels,
        private array $defaultSort,
    ) {}

    public function isTranslatable(): bool
    {
        return array_any($this->columns, fn (Column $column): bool => $column instanceof TextColumn && $column->isTranslatable);
    }

    /**
     * What the list orders by, a translated column by its value in the language.
     *
     * @return list<ModelColumn<Model, mixed>|RelatedColumn<*, mixed>|Aggregate> None for a name that the list doesn't sort by.
     */
    public function sortOf(string $name, ?string $locale = null): array
    {
        return array_map(
            fn (ModelColumn|RelatedColumn|Aggregate $column) => $locale !== null && $column instanceof ModelColumn && $this->translates($column) ? self::in($column, $locale) : $column,
            $this->sorted($name),
        );
    }

    /**
     * Where the search looks, in the languages of a translated column.
     *
     * @return list<ModelColumn<Model, mixed>|RelatedColumn<*, mixed>>
     */
    public function searchedIn(?string $locale): array
    {
        $locales = $locale === null ? [] : Translations::current()->searched($locale);

        return array_merge([], ...array_map(fn (ModelColumn|RelatedColumn $column): array => $column instanceof ModelColumn && $this->translates($column)
            ? array_map(fn (string $locale): ModelColumn => self::in($column, $locale), $locales)
            : [$column], $this->searched));
    }

    /**
     * The columns that a search from no list looks in, a translated one in the languages of the page.
     *
     * @param  list<ModelColumn<Model, mixed>|RelatedColumn<*, mixed>>  $columns
     * @param  \Halogen\Resource<Model>  $resource
     * @return list<ModelColumn<Model, mixed>|RelatedColumn<*, mixed>>
     */
    public static function inLanguages(array $columns, Resource $resource): array
    {
        $translations = Translations::current();
        $shown = $translations->shown();
        $locales = $shown === null ? [] : $translations->searched($shown);
        $model = new ($resource->model());

        return array_merge([], ...array_map(fn (ModelColumn|RelatedColumn $column): array => $column instanceof ModelColumn && $translations->translates($model, $column->name())
            ? array_map(fn (string $locale): ModelColumn => self::in($column, $locale), $locales)
            : [$column], $columns));
    }

    /** @param ModelColumn<Model, mixed> $column */
    private function translates(ModelColumn $column): bool
    {
        return array_any($this->columns, fn (Column $one): bool => $one instanceof TextColumn && $one->isTranslatable && $one->name() === $column->name());
    }

    /**
     * The JSON path of the language, which Laravel's grammars read.
     *
     * @param  ModelColumn<Model, mixed>  $column
     * @return ModelColumn<Model, mixed>
     */
    private static function in(ModelColumn $column, string $locale): ModelColumn
    {
        return new ModelColumn($column->model(), "{$column->name()}->{$locale}");
    }

    /** @return list<ModelColumn<Model, mixed>|RelatedColumn<*, mixed>|Aggregate> */
    private function sorted(string $name): array
    {
        return array_find($this->columns, fn (Column $column): bool => $column->isSortable && $column->name() === $name)?->sortColumns()
            ?? array_values(array_filter(array_map(fn (Sort $level) => $level->column, $this->defaultSort), fn (ModelColumn|Aggregate $column): bool => $column->name() === $name));
    }

    /** @return list<SortLevel> */
    public function defaultSort(): array
    {
        return array_map(fn (Sort $level): SortLevel => $level->level(), $this->defaultSort);
    }

    /** The tab of a name, or else the one that the list opens on. */
    public function tab(?string $name): ?Tab
    {
        $named = fn (?string $name): ?Tab => array_find($this->tabs, fn (Tab $tab): bool => $tab->name === $name);

        return $named($name) ?? $named($this->declared->defaultTab) ?? $this->tabs[0] ?? null;
    }

    /**
     * The table with only these columns, whose search and filters still know what the others withhold.
     *
     * @param  list<string>  $names
     */
    public function only(array $names): self
    {
        $columns = array_map(fn (string $name): ?Column => array_find($this->columns, fn (Column $column): bool => $column->name() === $name), $names);

        return new self($this->declared, array_values(array_filter($columns)), $this->filters, $this->tabs, $this->searched, $this->searchLabels, $this->defaultSort);
    }

    /** The table on numbered pages, whichever way the resource's own list pages. */
    public function numbered(): self
    {
        return new self($this->declared->numbered(), $this->columns, $this->filters, $this->tabs, $this->searched, $this->searchLabels, $this->defaultSort);
    }
}
