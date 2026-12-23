<?php

declare(strict_types=1);

namespace Halogen\Http;

use Halogen\Eloquent\Column as ModelColumn;
use Halogen\Eloquent\RelatedColumn;
use Halogen\Form\Field;
use Halogen\Resource;
use Halogen\Schema\SortLevel;
use Halogen\Table\Column;
use Halogen\Table\Filter;
use Illuminate\Database\Eloquent\Model;
use SortDirection;

/** @internal */
final readonly class ListTables
{
    public function __construct(private ResourceAccess $access) {}

    /** @param \Halogen\Resource<*> $resource */
    public function of(Resource $resource): ListTable
    {
        $table = $resource->resolveTable();
        $columns = $shown = $withheld = [];
        foreach ($table->columns as $column) {
            // The policy decides on each row, so the order of the list or its length would tell a value that a row leaves out.
            $isByRecord = $this->access->decidesByRecord($resource, $column);
            if (! $isByRecord && ! $this->access->shows($resource, $column, null)) {
                $withheld[] = $column->name();

                continue;
            }
            $isOpen = ! $isByRecord && ! $this->isHidden($column->column);
            $columns[] = $isOpen ? $column : $column->withoutQuery();
            $isOpen ? $shown[] = $column->name() : $withheld[] = $column->name();
        }
        $fields = array_filter($resource->resolveForm()->fields, fn (Field $field): bool => ! $this->access->shows($resource, $field, null));
        $withheld = array_diff([...$withheld, ...array_map(fn (Field $field): string => $field->name(), $fields)], $shown);

        $sorted = $table->defaultSort;
        if ($sorted !== null && (in_array($sorted->name(), $withheld, true) || $this->isHidden($sorted))) {
            $sorted = null;
        }

        return new ListTable(
            $columns,
            array_values(array_filter($table->filters, fn (Filter $filter): bool => ! $this->isHidden($filter->column) && ! $this->tells($filter, $shown, $withheld))),
            $sorted,
            $sorted === null ? null : new SortLevel($table->defaultSortDirection === SortDirection::Descending, $sorted->name()),
        );
    }

    /**
     * Whether the filter tells what the user doesn't see: its column's value, or the record that a foreign key names.
     *
     * @param  list<string>  $shown
     * @param  array<string>  $withheld
     */
    private function tells(Filter $filter, array $shown, array $withheld): bool
    {
        $column = $filter->column;
        if (! $column instanceof RelatedColumn) {
            return in_array($column->name(), $withheld, true);
        }
        $title = "{$column->relation()}__{$column->name()}";

        return ! in_array($title, $shown, true) && array_intersect([$title, $column->belongsTo()->getForeignKeyName()], $withheld) !== [];
    }

    /**
     * Whether the model keeps the attribute out of its arrays, as it does a password.
     *
     * @param  ModelColumn<Model, mixed>|RelatedColumn<*, mixed>  $column
     */
    private function isHidden(ModelColumn|RelatedColumn $column): bool
    {
        return in_array($column->name(), $column->holder()->getHidden(), true);
    }
}
