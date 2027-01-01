<?php

declare(strict_types=1);

namespace Halogen\Http;

use Closure;
use Halogen\Eloquent\Aggregate;
use Halogen\Eloquent\Column as ModelColumn;
use Halogen\Eloquent\RelatedColumn;
use Halogen\I18n\Translations;
use Halogen\Resource;
use Halogen\Schema\ListLayout;
use Halogen\Schema\SearchMode;
use Halogen\Schema\SortLevel;
use Halogen\Table\Board;
use Halogen\Table\Calendar;
use Halogen\Table\Column;
use Halogen\Table\Filter;
use Halogen\Table\Group;
use Halogen\Table\Ordering;
use Halogen\Table\Planner;
use Halogen\Table\Sort;
use Halogen\Table\Tab;
use Halogen\Table\Table;
use Halogen\Table\TextColumn;
use Halogen\Table\Tree;
use Illuminate\Database\Eloquent\Model;

/**
 * A resource's table as the user sees it. What it withholds from them can't be searched, sorted or filtered by.
 *
 * @internal
 */
final class ListTable
{
    /**
     * @param  list<Column>  $columns
     * @param  list<Filter>  $filters
     * @param  list<Tab>  $tabs
     * @param  list<ModelColumn<Model, mixed>|RelatedColumn<*, mixed>>  $searched
     * @param  list<string>|null  $searchLabels  Where the search looks in a column that the list doesn't mark.
     * @param  list<Sort>  $defaultSort
     * @param  list<Group>  $groups
     * @param  ?Tree  $tree  How the records stand under one another.
     * @param  SearchMode  $searchMode  How the user's search finds its words.
     * @param  bool  $isSearchedUsing  Whether the host's own conditions search for the user.
     * @param  bool  $isReorderable  Whether the user puts the records in order.
     */
    public function __construct(
        public private(set) Table $declared,
        public private(set) array $columns,
        public readonly array $filters,
        public readonly array $tabs,
        public private(set) array $searched,
        public private(set) ?array $searchLabels,
        private readonly array $defaultSort,
        public private(set) array $groups = [],
        public private(set) ?Board $board = null,
        public private(set) ?Calendar $calendar = null,
        public private(set) ?Planner $planner = null,
        public private(set) bool $isReorderable = false,
        public private(set) ?Tree $tree = null,
        public readonly SearchMode $searchMode = SearchMode::Contains,
        public readonly bool $isSearchedUsing = false,
    ) {}

    public function isTranslatable(): bool
    {
        return array_any($this->columns, fn (Column $column): bool => $column instanceof TextColumn && $column->isTranslatable || Translations::current()->translatesRelated($column->column));
    }

    /**
     * What the list orders by, a translated column by its value in the language.
     *
     * @return list<ModelColumn<Model, mixed>|RelatedColumn<*, mixed>|Aggregate|Closure> None for a name that the list doesn't sort by.
     */
    public function sortOf(string $name, ?string $locale = null): array
    {
        return array_map(fn (ModelColumn|RelatedColumn|Aggregate|Closure $column) => match (true) {
            $column instanceof RelatedColumn => self::inLanguage($column, $locale),
            $locale !== null && $column instanceof ModelColumn && $this->translates($column) => $column->inLocale($locale),
            default => $column,
        }, $this->sorted($name));
    }

    /**
     * Where the search looks, in the languages of a translated column.
     *
     * @return list<ModelColumn<Model, mixed>|RelatedColumn<*, mixed>>
     */
    public function searchedIn(?string $locale): array
    {
        return $this->read($this->searched, $locale);
    }

    /**
     * The columns that a search from no list looks in, a translated one in the languages of the page.
     *
     * @param  list<ModelColumn<Model, mixed>|RelatedColumn<*, mixed>>  $columns
     * @return list<ModelColumn<Model, mixed>|RelatedColumn<*, mixed>>
     */
    public static function inLanguages(array $columns): array
    {
        return self::searchedAs($columns, null, fn (ModelColumn $column): bool => Translations::current()->translates($column->holder(), $column->name()));
    }

    /**
     * @param  list<ModelColumn<Model, mixed>|RelatedColumn<*, mixed>>  $columns
     * @param  Closure(ModelColumn<Model, mixed>): bool  $isTranslated
     * @return list<ModelColumn<Model, mixed>|RelatedColumn<*, mixed>>
     */
    private static function searchedAs(array $columns, ?string $locale, Closure $isTranslated): array
    {
        $translations = Translations::current();
        $locale ??= $translations->shown();
        $locales = $locale === null ? [] : $translations->searched($locale);

        return array_merge([], ...array_map(fn (ModelColumn|RelatedColumn $column): array => ($column instanceof RelatedColumn ? $translations->translates($column->holder(), $column->name()) : $isTranslated($column))
            ? array_map(fn (string $locale): ModelColumn|RelatedColumn => $column->inLocale($locale), $locales)
            : [$column], $columns));
    }

    /**
     * What an order by a related column, or by the one that titles the records, reads: a translated one's value in the
     * language, by default that of the page.
     *
     * @param  ModelColumn<Model, mixed>|RelatedColumn<*, mixed>  $title
     * @return ModelColumn<Model, mixed>|RelatedColumn<*, mixed>
     */
    public static function inLanguage(ModelColumn|RelatedColumn $title, ?string $locale = null): ModelColumn|RelatedColumn
    {
        $translations = Translations::current();
        $locale ??= $translations->shown();

        return $locale !== null && $translations->translates($title->holder(), $title->name()) ? $title->inLocale($locale) : $title;
    }

    /**
     * @param  list<ModelColumn<Model, mixed>|RelatedColumn<*, mixed>>  $columns
     * @return list<ModelColumn<Model, mixed>|RelatedColumn<*, mixed>>
     */
    private function read(array $columns, ?string $locale): array
    {
        return self::searchedAs($columns, $locale, fn (ModelColumn $column): bool => $locale !== null && $this->translates($column));
    }

    /** @param ModelColumn<Model, mixed> $column */
    private function translates(ModelColumn $column): bool
    {
        return array_any($this->columns, fn (Column $one): bool => $one instanceof TextColumn && $one->isTranslatable && $one->name() === $column->name());
    }

    /** How the list orders by the column of a name. */
    public function orderingOf(string $name): Ordering
    {
        return array_find($this->columns, fn (Column $column): bool => $column->name() === $name)?->ordering() ?? new Ordering;
    }

    /** @return list<ModelColumn<Model, mixed>|RelatedColumn<*, mixed>|Aggregate|Closure> */
    private function sorted(string $name): array
    {
        return array_find($this->columns, fn (Column $column): bool => $column->isSortable && $column->name() === $name)?->sortColumns()
            ?? array_values(array_filter(array_map(fn (Sort $level) => $level->name === $name ? $level->column ?? $level->order : null, $this->defaultSort)));
    }

    /** @return list<SortLevel> */
    public function defaultSort(): array
    {
        return array_map(fn (Sort $level): SortLevel => $level->level(), $this->defaultSort);
    }

    public function group(?string $name): ?Group
    {
        return $name === null ? null : array_find($this->groups, fn (Group $group): bool => $group->name() === $name);
    }

    /** The group that the list opens on, which the user may not see. */
    public function defaultGroup(): ?SortLevel
    {
        return $this->group($this->declared->defaultGroup)?->level();
    }

    /** @return list<ModelColumn<Model, mixed>|RelatedColumn<*, mixed>> What a column's own search looks in, or none for a column without one. */
    public function searchedAlone(string $name, ?string $locale = null): array
    {
        return $this->read(array_find($this->columns, fn (Column $column): bool => $column->isSearchedAlone && $column->name() === $name)?->searchColumns() ?? [], $locale);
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

        return $this->withColumns(array_values(array_filter($columns)));
    }

    /**
     * The table with these columns, which a widget or a screen asks for by name, so that one that the list hides until its
     * user shows it is shown.
     *
     * @param  list<string>  $names
     */
    public function named(array $names): self
    {
        $table = $this->only($names);

        return $table->withColumns(array_map(fn (Column $column): Column => $column->shownByDefault(), $table->columns));
    }

    /** @return list<string> */
    public function columnNames(): array
    {
        return array_map(fn (Column $column): string => $column->name(), $this->columns);
    }

    /** With a page size of its widget among those that it offers. */
    public function offering(int $size): self
    {
        $table = clone $this;
        $table->declared = $this->declared->offering($size);

        return $table;
    }

    /** @param list<Column> $columns The same columns, with what only the schema knows. */
    public function withColumns(array $columns): self
    {
        $table = clone $this;
        $table->columns = $columns;

        return $table;
    }

    public function withoutSearch(): self
    {
        $table = $this->withColumns(array_map(fn (Column $column): Column => $column->withoutSearch(), $this->columns));
        [$table->searched, $table->searchLabels] = [[], null];

        return $table;
    }

    /**
     * The columns that each record carries for the board, the calendar and the planner, whether or not a cell shows them.
     *
     * @return list<string>
     */
    public function carried(): array
    {
        $columns = array_filter([$this->board?->column, ...($this->calendar?->span->columns() ?? []), ...($this->planner?->span->columns() ?? []), $this->planner?->row()]);

        return array_values(array_unique(array_map(fn (ModelColumn $column): string => $column->name(), $columns)));
    }

    /** The table as rows alone, on another page than the resource's own list. */
    public function asRows(): self
    {
        $table = clone $this;
        [$table->board, $table->calendar, $table->planner, $table->isReorderable, $table->tree] = [null, null, null, false, null];
        $table->columns = array_map(fn (Column $column): Column => $column->isLazy ? $column->withRows() : $column, $table->columns);

        return $table;
    }

    /** The table for its calendar or its planner alone, on another page than the resource's own list. */
    public function onLayout(ListLayout $layout): self
    {
        $table = $this->asRows();
        $table->calendar = $layout === ListLayout::Calendar ? $this->calendar : null;
        $table->planner = $layout === ListLayout::Planner ? $this->planner : null;

        return $table;
    }

    /** The table as rows on a page that asks the server nothing more, such as an AI client's card. */
    public function still(): self
    {
        return new self($this->declared->still(), array_map(fn (Column $column): Column => $column->still(), $this->columns), [], [], [], null, []);
    }

    /** The table that a form chooses from: numbered pages without groups, whatever the resource's own list does. */
    public function numbered(): self
    {
        $table = $this->asRows();
        $table->declared = $this->declared->numbered();
        $table->groups = [];

        return $table;
    }
}
