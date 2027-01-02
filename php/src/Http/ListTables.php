<?php

declare(strict_types=1);

namespace Halogen\Http;

use Closure;
use Halogen\Action\InputText;
use Halogen\Eloquent\Aggregate;
use Halogen\Eloquent\Column as ModelColumn;
use Halogen\Eloquent\Dialect;
use Halogen\Eloquent\RelatedColumn;
use Halogen\Eloquent\Relation;
use Halogen\Form\Field;
use Halogen\I18n\Words;
use Halogen\Resource;
use Halogen\Schema\SearchMode;
use Halogen\Table\Column;
use Halogen\Table\Computed;
use Halogen\Table\Constraint;
use Halogen\Table\EditableColumn;
use Halogen\Table\Filter;
use Halogen\Table\FormFilter;
use Halogen\Table\Group;
use Halogen\Table\ProgressColumn;
use Halogen\Table\QueryBuilder;
use Halogen\Table\Sort;
use Halogen\Table\Tab;
use Halogen\Table\Table;
use Halogen\Widgets\RelatedTrend;
use Illuminate\Contracts\Container\Container;
use Illuminate\Database\Eloquent\Model;
use Illuminate\Database\Eloquent\Relations\BelongsTo;
use Illuminate\Validation\ValidationException;

/** @internal */
final readonly class ListTables
{
    public function __construct(private ResourceAccess $access, private Container $container) {}

    /**
     * @param  \Halogen\Resource<*>  $resource
     * @param  Sort|null  $sort  What a widget sorts by in place of the table's own.
     */
    public function of(Resource $resource, ?Sort $sort = null): ListTable
    {
        $table = $this->access->table($resource);
        [$open] = $columns = $this->columns($resource, $table);
        $isOpen = $this->isOpen($resource, $columns);
        $shown = array_map(fn (Column $column): string => $column->name(), $open);

        $columns = [];
        foreach ($table->columns as $at => $column) {
            if ($column->isHidden || ! $this->access->decidesByRecord($resource, $column) && ! $this->access->shows($resource, $column, null)) {
                continue;
            }
            // A computed column shows what its closure returns, and its order would tell what the columns behind it hold.
            $isQueried = isset($open[$at]) && (! $column->column instanceof Computed || array_all([...$column->sortColumns(), ...$column->searchColumns()], $isOpen));
            $column = $isQueried ? $column : $column->withoutQuery();
            if ($column instanceof EditableColumn && ! array_any($resource->resolveForm()->fields, fn (Field $field): bool => $field->name() === $column->name() && $this->access->mayLetEdit($resource, $field))) {
                $column = $column->locked();
            }
            if ($column instanceof ProgressColumn && $column->maximum instanceof ModelColumn && ! $isOpen($column->maximum)) {
                $column = $column->withoutMaximum();
            }
            $columns[] = $column->description !== null && ! $isOpen($column->description) ? $column->withoutDescription() : $column;
        }

        $extra = self::compared($table, array_values(array_filter($table->searchable, $isOpen)));
        $searched = [...array_merge(...array_map(fn (Column $column): array => $column->isInListSearch ? $column->searchColumns() : [], $columns)), ...$extra];
        // What an index, an engine or the host finds in a withheld column would tell its value.
        $isWithheld = count($searched) < count($table->searchable) + array_sum(array_map(fn (Column $column): int => $column->isInListSearch ? count($column->searchColumns()) : 0, $table->columns));
        $mode = $table->searchMode;
        if ($mode !== SearchMode::Trigram && ($isWithheld || $mode === SearchMode::FullText && (ListSearch::indexed($searched) === [] || ! Dialect::hasFullText(new ($resource->model()))))) {
            $mode = SearchMode::Contains;
        }

        $tree = $table->nesting();
        $tree = $tree !== null && $isOpen($tree->column()) ? $tree : null;

        return new ListTable(
            $table,
            $columns,
            $this->filters($resource, $table, $isOpen),
            array_values(array_filter($table->tabs, fn (Tab $tab): bool => $this->access->offers($resource, $tab) && array_all($tab->filters, fn (array $filter): bool => $isOpen($filter[0])))),
            $searched,
            $this->searchLabels($columns, $extra),
            array_values(array_filter($sort === null ? $table->defaultSort : [$sort], fn (Sort $level): bool => $level->column === null || ($level->column instanceof Aggregate ? in_array($level->name, $shown, true) : $isOpen($level->column)))),
            array_values(array_filter($table->groups, fn (Group $group): bool => $isOpen($group->column))),
            $table->board !== null && $isOpen($table->board->column) && ($table->board->title === null || $isOpen($table->board->title)) ? $table->board : null,
            $table->calendar?->shownTo($isOpen),
            $table->position !== null && ! $table->isReadOnly && $isOpen($table->position) && ($tree !== null || $table->parent === null) && $this->access->allows($resource, 'reorder'),
            $tree,
            $mode,
            $table->searchedUsing !== null && ! $isWithheld,
        );
    }

    /**
     * @param  \Halogen\Resource<*>  $resource
     * @param  Closure(ModelColumn<*, mixed>|RelatedColumn<*, mixed>|Aggregate): bool  $isOpen
     * @return list<Filter>
     */
    private function filters(Resource $resource, Table $table, Closure $isOpen): array
    {
        $filters = [];
        foreach ($table->filters as $filter) {
            if (! $this->access->offers($resource, $filter)) {
                continue;
            }
            if ($filter instanceof QueryBuilder) {
                $filter = $filter->only(fn (Constraint $constraint): bool => $constraint->column instanceof Relation ? $this->isOpenRelation($constraint->column, $isOpen) : $isOpen($constraint->column));
                if ($filter->offered() === []) {
                    continue;
                }
            } elseif ($filter instanceof FormFilter) {
                $fields = array_values(array_filter($filter->form()->fields, fn (Field $field): bool => $this->access->shows($resource, $field, null)));
                // A copy, since the form's own field is every user's.
                $fields = array_map(fn (Field $field): Field => $this->access->edits($resource, $field, null) ? $field : (clone $field)->lock(), $fields);
                $input = $filter->inputClass();
                $filter = $filter->shownAs($this->access->form($resource, $fields, null), /** @return array<string, mixed>|null */
                    function (array $asked) use ($resource, $fields, $input): ?array {
                        try {
                            // The form reads the related records, whose lists read their tables here.
                            return $this->container->make(RecordForm::class)->input($resource, $fields, DashboardFilters::typed(InputText::typed($input, $asked), $fields));
                        } catch (ValidationException) {
                            return null;
                        }
                    });
            }
            if ($filter->column === null ? ! in_array($filter->name, $resource->withheld(), true) : $isOpen($filter->column)) {
                $filters[] = $filter;
            }
        }

        return $filters;
    }

    /**
     * Whether a record has a related one tells the foreign key that is null.
     *
     * @param  Relation<*>  $relation
     * @param  Closure(ModelColumn<*, mixed>|RelatedColumn<*, mixed>|Aggregate): bool  $isOpen
     */
    private function isOpenRelation(Relation $relation, Closure $isOpen): bool
    {
        $of = (new ($relation->model()))->{$relation->name()}();

        return ! $of instanceof BelongsTo || $isOpen(new ModelColumn($relation->model(), $of->getForeignKeyName()));
    }

    /**
     * Those of the columns that the user sees on every record, so that a query by one tells them nothing that a page doesn't.
     *
     * @param  \Halogen\Resource<*>  $resource
     * @param  list<ModelColumn<Model, mixed>|RelatedColumn<*, mixed>>  $columns
     * @return list<ModelColumn<Model, mixed>|RelatedColumn<*, mixed>>
     */
    public function open(Resource $resource, array $columns): array
    {
        $table = $this->access->table($resource);

        return self::compared($table, array_values(array_filter($columns, $this->isOpen($resource, $this->columns($resource, $table)))));
    }

    /**
     * The columns as the table's own search compares their text.
     *
     * @param  list<ModelColumn<Model, mixed>|RelatedColumn<*, mixed>>  $columns
     * @return list<ModelColumn<Model, mixed>|RelatedColumn<*, mixed>>
     */
    private static function compared(Table $table, array $columns): array
    {
        $exact = array_merge([], ...array_map(fn (Column $column): array => $column->exactColumns(), $table->columns));

        return array_map(fn (ModelColumn|RelatedColumn $column): ModelColumn|RelatedColumn => in_array($column, $exact) ? $column->exactly() : $column, $columns);
    }

    /**
     * @param  \Halogen\Resource<*>  $resource
     * @param  array{array<int, Column>, array<int, Column>}  $columns
     * @return Closure(ModelColumn<*, mixed>|RelatedColumn<*, mixed>|Aggregate): bool
     */
    private function isOpen(Resource $resource, array $columns): Closure
    {
        [$open, $closed] = $columns;
        $fields = array_filter($resource->resolveForm()->fields, fn (Field $field): bool => ! $this->access->shows($resource, $field, null));
        $shown = array_map(fn (Column $column): string => $column->name(), $open);
        $closed = array_map(fn (Column|Field $item): string => $item->name(), [...$closed, ...array_values($fields)]);
        if ($resource->lens() !== null) {
            // What the resource's own list keeps from the user, a lens neither sorts nor filters by.
            $closed = [...$closed, ...array_map(fn (Column $column): string => $column->name(), $this->columns($resource, $resource->ownTable())[1])];
        }
        $withheld = array_diff($closed, $shown);

        return fn (ModelColumn|RelatedColumn|Aggregate $column): bool => ! $this->isHidden($column) && ! $this->tells($column, $shown, $withheld)
            && ! $resource->withholds($column instanceof RelatedColumn ? "{$column->relation()}__{$column->name()}" : $column->name(), $column);
    }

    /**
     * The names of the columns and the fields that the policy keeps from the user, on some records at least.
     *
     * @param  \Halogen\Resource<*>  $resource
     * @return list<string>
     */
    public function withheld(Resource $resource): array
    {
        $items = [...$resource->resolveTable()->columns, ...$resource->resolveForm()->fields];

        return array_values(array_map(
            fn (Column|Field $item): string => $item->name(),
            array_filter($items, fn (Column|Field $item): bool => ! $this->access->shows($resource, $item, null)),
        ));
    }

    /**
     * The columns that the user sees on every record, and the others.
     *
     * @param  \Halogen\Resource<*>  $resource
     * @return array{array<int, Column>, array<int, Column>}
     */
    private function columns(Resource $resource, Table $table): array
    {
        $open = $closed = [];
        foreach ($table->columns as $at => $column) {
            // Where the policy decides on each row, the order of the list or its length would tell a value that a row leaves
            // out, and `shows()` without a record says no.
            $source = $column->column;
            $isOpen = ! $column->isHidden && $this->access->shows($resource, $column, null) && ($source instanceof Computed || $source instanceof RelatedTrend || ! $this->isHidden($source));
            $isOpen ? $open[$at] = $column : $closed[$at] = $column;
        }

        return [$open, $closed];
    }

    /**
     * @param  list<Column>  $columns
     * @param  list<ModelColumn<Model, mixed>|RelatedColumn<*, mixed>>  $extra
     * @return list<string>|null Null where the list shows each column that the search looks in.
     */
    private function searchLabels(array $columns, array $extra): ?array
    {
        $names = array_map(fn (ModelColumn|RelatedColumn $source): string => $source instanceof RelatedColumn ? "{$source->relation()}__{$source->name()}" : $source->name(), $extra);
        $unshown = array_diff($names, array_map(fn (Column $column): string => $column->name(), $columns));
        if ($unshown === []) {
            return null;
        }
        $labels = array_map(fn (Column $column): string => $column->shownLabel(), array_filter($columns, fn (Column $column): bool => $column->isSearchable && $column->isInListSearch));

        return array_values(array_unique([...$labels, ...array_map(fn (string $name): string => Words::column($name), $unshown)]));
    }

    /**
     * Whether a query by the column tells what the user doesn't see: its value, or the record that a foreign key names.
     *
     * @param  ModelColumn<Model, mixed>|RelatedColumn<*, mixed>|Aggregate  $column
     * @param  array<string>  $shown
     * @param  array<string>  $withheld
     */
    private function tells(ModelColumn|RelatedColumn|Aggregate $column, array $shown, array $withheld): bool
    {
        if (! $column instanceof RelatedColumn) {
            return in_array($column->name(), $withheld, true);
        }
        $title = "{$column->relation()}__{$column->name()}";
        $key = is_a((string) $column->relationType(), BelongsTo::class, true) ? [$column->belongsTo()->getForeignKeyName()] : [];

        return ! in_array($title, $shown, true) && array_intersect([$title, ...$key], $withheld) !== [];
    }

    /**
     * Whether the model keeps the attribute out of its arrays, as it does a password.
     *
     * @param  ModelColumn<Model, mixed>|RelatedColumn<*, mixed>|Aggregate  $column
     */
    private function isHidden(ModelColumn|RelatedColumn|Aggregate $column): bool
    {
        $column = $column instanceof Aggregate ? $column->column() : $column;

        return $column !== null && in_array($column->name(), $column->holder()->getHidden(), true);
    }
}
