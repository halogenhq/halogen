<?php

declare(strict_types=1);

namespace Tests;

use App\Models\Order;
use App\Models\Product;
use Halogen\Eloquent\Columns;
use Halogen\Entries\Infolist;
use Halogen\Entries\SparklineEntry;
use Halogen\Form\Form;
use Halogen\Resource;
use Halogen\Table\Computed;
use Halogen\Table\Table;
use Illuminate\Database\Eloquent\Model;
use LogicException;
use ReflectionFunction;
use ReflectionNamedType;

/**
 * A resource whose form, table or infolist is a sample's.
 *
 * @extends \Halogen\Resource<Model>
 */
final class SampleResource extends Resource
{
    public function __construct(private readonly Form|Table|Infolist $sample)
    {
        $first = match (true) {
            $sample instanceof Form => $sample->fields[0] ?? null,
            $sample instanceof Table => $sample->columns[0],
            default => $sample->entries[0],
        };
        $column = $first?->column;
        // A note between the fields has no column, so it stands in an order's form.
        $model = match (true) {
            $first === null => Order::class,
            // Its closure takes the collection that a list's column gives it.
            $first instanceof SparklineEntry && $column instanceof Computed => Product::class,
            $column instanceof Computed => self::modelOf($column),
            default => $column?->model(),
        };
        if ($model === null || ! is_subclass_of($model, Model::class)) {
            throw new LogicException('A sample starts with a column of its model.');
        }
        $this->model = $model;
    }

    /** The model of the record that a computed column's closure takes. */
    private static function modelOf(Computed $column): ?string
    {
        $type = (new ReflectionFunction($column->state))->getParameters()[0]->getType();

        return $type instanceof ReflectionNamedType ? $type->getName() : null;
    }

    public function form(Columns $record): Form
    {
        return $this->sample instanceof Form ? $this->sample : Form::make([]);
    }

    public function table(Columns $record): Table
    {
        return $this->sample instanceof Table ? $this->sample : Table::make([]);
    }

    public function infolist(Columns $record): ?Infolist
    {
        return $this->sample instanceof Infolist ? $this->sample : null;
    }
}
