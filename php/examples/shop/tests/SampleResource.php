<?php

declare(strict_types=1);

namespace Tests;

use App\Models\Category;
use App\Models\Order;
use App\Models\Product;
use BackedEnum;
use Halogen\Eloquent\Column;
use Halogen\Eloquent\Columns;
use Halogen\Entries\FileEntry;
use Halogen\Entries\Infolist;
use Halogen\Entries\SparklineEntry;
use Halogen\Form\DateTimePicker;
use Halogen\Form\Field;
use Halogen\Form\Form;
use Halogen\Form\Select;
use Halogen\Form\TextInput;
use Halogen\Form\Toggle;
use Halogen\Form\TreeSelect;
use Halogen\Resource;
use Halogen\Table\Column as Listed;
use Halogen\Table\Computed;
use Halogen\Table\EditableColumn;
use Halogen\Table\Table;
use Illuminate\Database\Eloquent\Model;
use Illuminate\Support\Facades\Schema;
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
            // Its closure takes the collection that a list's column gives it, or any record.
            ($first instanceof SparklineEntry || $first instanceof FileEntry) && $column instanceof Computed => Product::class,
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
        return match (true) {
            $this->sample instanceof Form => $this->sample,
            $this->sample instanceof Table => Form::make(self::written($this->sample)),
            default => Form::make([]),
        };
    }

    /**
     * The fields of what the list writes itself, which its page leaves to the resource's own form.
     *
     * @return list<Field>
     */
    private static function written(Table $table): array
    {
        $fields = [];
        $columns = [
            $table->board?->column,
            ...$table->calendar?->span->moved() ?? [],
            ...$table->planner?->span->moves ? [$table->planner->row(), ...$table->planner->span->moved()] : [],
            ...array_map(fn (Listed $column): mixed => $column instanceof EditableColumn ? $column->column : null, $table->columns),
        ];
        foreach (array_filter($columns, fn (mixed $column): bool => $column instanceof Column) as $column) {
            $model = new ($column->model());
            $cast = $model->getCasts()[$column->name()] ?? 'string';
            $field = match (true) {
                $column->name() === 'category_id' => Select::relationship((new Columns(Product::class))->category->name),
                $cast === 'boolean' => Toggle::make($column),
                $cast === 'datetime' => DateTimePicker::make($column),
                is_subclass_of($cast, BackedEnum::class) => Select::enum($column),
                default => TextInput::make($column),
            };
            $isNullable = array_find(Schema::getColumns($model->getTable()), fn (array $stored): bool => $stored['name'] === $column->name())['nullable'] ?? false;
            $fields[$column->name()] = $isNullable ? $field : $field->required();
        }

        if ($table->parent !== null) {
            $category = new Columns(Category::class);
            $fields['parent_id'] = TreeSelect::relationship($category->parent->name, $category->parent->parent_id)->nullable()->ignoreRecord();
        }

        return array_values($fields);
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
