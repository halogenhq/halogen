<?php

declare(strict_types=1);

namespace Halogen\Http;

use Halogen\Eloquent\Columns;
use Halogen\Form\Form;
use Halogen\Resource;
use Halogen\Schema\SortLevel;
use Halogen\Table\Column;
use Halogen\Table\Filter;
use Halogen\Table\Pagination;
use Halogen\Table\SourceQuery;
use Halogen\Table\Table;
use Halogen\Table\TableSource;
use Illuminate\Database\Eloquent\Builder;
use Illuminate\Database\Eloquent\Model;
use Illuminate\Pagination\LengthAwarePaginator;
use Illuminate\Pagination\Paginator;
use Illuminate\Support\Collection;
use SortDirection;

/**
 * The source of a page's table as what shows a list takes a resource. The page's own abilities open it.
 *
 * @internal
 *
 * @extends \Halogen\Resource<Model>
 */
final class SourceResource extends Resource
{
    // Past this an offset is no whole number.
    private const int MAX_PAGE = 1_000_000_000;

    /** @param TableSource<Model> $source */
    public function __construct(public readonly PageResource $page, public readonly TableSource $source)
    {
        $this->model = $source->model();
    }

    public function slug(): string
    {
        return $this->page->slug();
    }

    public function cluster(): ?string
    {
        return $this->page->cluster();
    }

    public function form(Columns $columns): Form
    {
        return Form::make([]);
    }

    public function table(Columns $columns): Table
    {
        return $this->source->resolveTable();
    }

    /** The rows have no table, which nothing may read. */
    public function query(Builder $query): Builder
    {
        return $query->whereRaw('1 = 0');
    }

    /** @return LengthAwarePaginator<int, Model>|Paginator<int, Model> */
    public function read(ListTable $table, ListQuery $asked, string $pageName): LengthAwarePaginator|Paginator
    {
        $isPaged = $table->declared->pagination !== Pagination::None;
        $query = new SourceQuery(
            $asked->search,
            array_map(fn ($column): string => $column->name(), $table->searched),
            $this->sorted($asked->sort, $isPaged),
            [...$asked->filters, ...$asked->fields],
            $isPaged ? min($asked->page ?? 1, self::MAX_PAGE) : 1,
            $table->declared->perPage($asked->perPage),
        );
        $page = $this->source->records($query);
        $rows = new Collection(iterator_to_array($page->rows, false));
        $options = ['path' => request()->url(), 'pageName' => $pageName];

        return $page->total === null
            ? new Paginator($rows, $query->perPage, $query->page, $options)
            : new LengthAwarePaginator($rows->take($query->perPage), max(0, $page->total), $query->perPage, $query->page, $options);
    }

    /** @return list<string> What the table asks that the source can't answer. */
    public function problems(): array
    {
        $table = $this->resolveTable();
        $sorts = $this->source->sorts();
        $key = $this->key();
        $asked = [
            ...array_map(fn (Column $column): string => $column->name(), array_filter($table->columns, fn (Column $column): bool => $column->isSortable)),
            ...array_map(fn ($level): string => $level->name, $table->defaultSort),
        ];
        $unsorted = array_unique(array_diff($asked, $sorts));
        $unfiltered = array_diff(array_map(fn (Filter $filter): string => $filter->name, $table->filters), $this->source->filterable());
        $isSearched = $table->searchable !== [] || array_any($table->columns, fn (Column $column): bool => $column->isSearchable);

        return array_keys(array_filter([
            ...array_fill_keys($table->sourceProblems(), true),
            'sortable() lacks ['.implode(', ', $unsorted).'], which the table sorts by.' => $unsorted !== [],
            "sortable() lacks the key [{$key}], which ends every order of a table with pages." => ! in_array($key, $sorts, true) && ($sorts !== [] || $table->pagination !== Pagination::None),
            'the table searches, and isSearchable() says that the source doesn\'t.' => $isSearched && ! $this->source->isSearchable(),
            'filterable() lacks ['.implode(', ', $unfiltered).'], which the table filters by.' => $unfiltered !== [],
        ]));
    }

    /**
     * @param  list<SortLevel>  $levels
     * @return array<string, SortDirection>
     */
    private function sorted(array $levels, bool $isPaged): array
    {
        $sort = [];
        foreach ($levels as $level) {
            $sort[$level->name] ??= $level->descending ? SortDirection::Descending : SortDirection::Ascending;
        }

        return $sort === [] && ! $isPaged ? [] : $sort + [$this->key() => SortDirection::Ascending];
    }

    private function key(): string
    {
        return new ($this->model())()->getKeyName();
    }
}
