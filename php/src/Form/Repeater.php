<?php

declare(strict_types=1);

namespace Halogen\Form;

use Closure;
use Halogen\Action\ClientAction;
use Halogen\Action\Input;
use Halogen\Eloquent\Column;
use Halogen\Eloquent\Columns;
use Halogen\Eloquent\RelatedColumn;
use Halogen\Eloquent\Relation;
use Halogen\I18n\Words;
use Halogen\Schema\Absent;
use Halogen\Schema\Operation;
use Halogen\Schema\Repeater as Schema;
use Halogen\Support\Name;
use Halogen\Support\Responsive;
use Illuminate\Database\Eloquent\Model;
use Illuminate\Database\Eloquent\Relations\BelongsToMany;
use Illuminate\Database\Eloquent\Relations\HasMany;
use Illuminate\Support\Collection;
use Illuminate\Support\Str;
use LogicException;

/**
 * A list of items that fill one form each, as cards or as the rows of a table. A column of the model holds them in JSON,
 * or they are the record's related records.
 *
 * @template TItem of Model|Input = Input
 */
final class Repeater extends ListField
{
    /**
     * @internal
     *
     * @var RelatedColumn<*, mixed>|null
     */
    public private(set) ?RelatedColumn $relation = null;

    /** @internal Whether the items are rows of the relation's join table. */
    public private(set) bool $isJoinTable = false;

    /** @var class-string<Model|Input> */
    private string $class;

    /** The fields of an item, which take its columns. */
    private Closure $components;

    private ?ItemForm $form = null;

    private ?string $relatedLabel = null;

    private bool $isSimple = false;

    /** @var int|array<string, int> */
    private int|array $columns = 1;

    /** @var int|array<string, int>|null */
    private int|array|null $grid = null;

    private bool $isCompact = false;

    private bool $hasItemNumbers = false;

    private ?int $defaultItems = null;

    private ?Closure $itemLabel = null;

    private ?Closure $extraActions = null;

    /** @var list<TableColumn> */
    private array $table = [];

    private ?Closure $order = null;

    /**
     * @internal
     *
     * @var array{afterCreate?: Closure, afterSave?: Closure, beforeDelete?: Closure, afterDelete?: Closure}
     */
    public private(set) array $hooks = [];

    /**
     * Keeps the items in a column that the model casts to an array. The item's class has a promoted property for each
     * field, as an action's input does:
     *
     *     Repeater::make($meetup->speakers, Speaker::class, fn (Columns $speaker): array => [
     *         TextInput::make($speaker->name)->required(),
     *     ])
     *
     * @template T of Input
     *
     * @param  Column<Model|Input, array<array-key, mixed>|Collection<covariant array-key, covariant mixed>>  $column
     * @param  class-string<T>  $item
     * @param  Closure(Columns<T>): list<Field|FormComponent>  $components
     * @return self<T>
     */
    public static function make(Column $column, string $item, Closure $components): self
    {
        /** @var self<T> $field */
        $field = new self($column);
        [$field->class, $field->components] = [$item, $components];

        return $field;
    }

    /**
     * Edits the records of a relation. A save creates, changes and deletes them with the record, each as the policy of
     * their own resource allows. A relation manager suits those that are many.
     *
     * @template T of Model
     *
     * @param  Relation<HasMany<T, covariant Model>>  $relation
     * @param  Closure(Columns<T>): list<Field|FormComponent>  $components
     * @return self<T>
     */
    public static function hasMany(Relation $relation, Closure $components): self
    {
        $column = new RelatedColumn($relation->model(), $relation->name(), $relation->relationType(), '');
        /** @var self<T> $field */
        $field = new self($column);
        [$field->relation, $field->components, $field->allowsReordering] = [$column, $components, false];

        return $field;
    }

    /**
     * Edits the rows of a relation's join table. Each item chooses a related record by its title, beside the fields of its
     * row, which the relation's own pivot class types:
     *
     *     Repeater::belongsToMany($user->categories->name, Beat::class, fn (Columns $beat): array => [
     *         DatePicker::make($beat->since),
     *     ])
     *
     * @template T of Model
     *
     * @param  RelatedColumn<BelongsToMany<covariant Model, covariant Model, *, *>, string>  $title
     * @param  class-string<T>  $pivot  The class that the relation names with `using()`.
     * @param  Closure(Columns<T>): list<Field|FormComponent>  $components
     * @return self<T>
     */
    public static function belongsToMany(RelatedColumn $title, string $pivot, Closure $components): self
    {
        /** @var self<T> $field */
        $field = new self($title);
        [$field->relation, $field->isJoinTable, $field->class, $field->components, $field->allowsReordering] = [$title, true, $pivot, $components, false];

        return $field;
    }

    /**
     * Shows each item as its one field, without a card.
     *
     * @return $this
     */
    public function simple(): static
    {
        $this->isSimple = true;

        return $this;
    }

    /**
     * Shows the items as the rows of a table. Each column heads the component of the schema in the same place.
     *
     * @param  list<TableColumn>  $columns
     * @return $this
     */
    public function table(array $columns): static
    {
        $this->table = $columns;

        return $this;
    }

    /**
     * How many columns an item lays its fields out in, by its own size.
     *
     * @param  int|array<string, int>  $columns
     * @return $this
     */
    public function columns(int|array $columns): static
    {
        $this->columns = $columns;

        return $this;
    }

    /**
     * Lays the cards out in columns.
     *
     * @param  int|array<string, int>  $columns
     * @return $this
     */
    public function grid(int|array $columns): static
    {
        $this->grid = $columns;

        return $this;
    }

    /** @return $this */
    public function compact(): static
    {
        $this->isCompact = true;

        return $this;
    }

    /**
     * How many blank items a new record starts with.
     *
     * @return $this
     */
    public function defaultItems(int $count): static
    {
        $this->defaultItems = $count;

        return $this;
    }

    /**
     * The field whose value heads each item, as in `itemLabel(fn (Columns $speaker) => $speaker->name)`.
     *
     * @param  Closure(Columns<TItem>): Column<TItem, mixed>  $field
     * @return $this
     */
    public function itemLabel(Closure $field): static
    {
        $this->itemLabel = $field;

        return $this;
    }

    /**
     * Starts each item's heading with its place.
     *
     * @return $this
     */
    public function itemNumbers(): static
    {
        $this->hasItemNumbers = true;

        return $this;
    }

    /**
     * Adds actions beside an item's own buttons, which the browser runs on the item's values.
     *
     * @param  Closure(Columns<TItem>): list<ClientAction>  $actions
     * @return $this
     */
    public function extraItemActions(Closure $actions): static
    {
        $this->extraActions = $actions;

        return $this;
    }

    /**
     * Labels the select of each item's related record, in a repeater of a join table's rows.
     *
     * @return $this
     */
    public function relatedLabel(string $label): static
    {
        $this->relatedLabel = $label;

        return $this;
    }

    /**
     * Keeps the order of related records in a column of theirs, which counts from 1. Without it, the user can't move them.
     *
     * @param  Closure(Columns<TItem>): Column<TItem, int>  $column
     * @return $this
     */
    public function orderColumn(Closure $column): static
    {
        $this->order = $column;
        $this->allowsReordering = true;

        return $this;
    }

    /**
     * Runs once a save created a related record from an item, in the save's transaction.
     *
     * @param  Closure(TItem): mixed  $hook
     * @return $this
     */
    public function afterCreate(Closure $hook): static
    {
        $this->hooks['afterCreate'] = $hook;

        return $this;
    }

    /**
     * Runs once a save changed a related record, in the save's transaction.
     *
     * @param  Closure(TItem): mixed  $hook
     * @return $this
     */
    public function afterSave(Closure $hook): static
    {
        $this->hooks['afterSave'] = $hook;

        return $this;
    }

    /**
     * Runs before a save deletes a related record that no item holds, once the policy allows it.
     *
     * @param  Closure(TItem): mixed  $hook
     * @return $this
     */
    public function beforeDelete(Closure $hook): static
    {
        $this->hooks['beforeDelete'] = $hook;

        return $this;
    }

    /**
     * @param  Closure(TItem): mixed  $hook
     * @return $this
     */
    public function afterDelete(Closure $hook): static
    {
        $this->hooks['afterDelete'] = $hook;

        return $this;
    }

    /** The column, or the relation as Laravel writes it in JSON. */
    public function name(): string
    {
        return $this->relation === null ? parent::name() : Str::snake($this->relation->relation());
    }

    /** @internal */
    public function isJson(): bool
    {
        return $this->relation === null;
    }

    public function itemForms(): array
    {
        if ($this->form === null) {
            /** @var list<Field|FormComponent> $components */
            $components = ($this->components)($this->itemColumns());
            if ($this->isJoinTable && $this->relation !== null) {
                $label = $this->relatedLabel ?? Words::text((new Name(class_basename($this->relation->holder())))->label());
                $components = [Select::ofJoinRow($this->relation)->label($label)->required()->distinct(), ...$components];
            }
            $this->form = new ItemForm(Form::make($components), $this->itemClass(), key: $this->relation === null || $this->isJoinTable ? null : $this->relation->keyName());
        }

        return [$this->form];
    }

    /** @internal */
    public function itemForm(mixed $item): ?ItemForm
    {
        return is_array($item) && ($item === [] || ! array_is_list($item)) ? $this->itemForms()[0] : null;
    }

    /** @internal */
    public function takesItemAfter(int $count): bool
    {
        return $this->maxItems === null || $count < $this->maxItems;
    }

    /**
     * What an item that the user adds starts with.
     *
     * @internal
     *
     * @return array<string, mixed>
     */
    public function startingItem(Operation $operation): array
    {
        $values = [];
        foreach ($this->itemForms()[0]->fields as $field) {
            if ($field->showsOn($operation)) {
                $count = $field instanceof self ? max($field->defaultItems, $field->minItems) : 0;
                $values += $count > 0 ? [$field->name() => array_fill(0, $count, $field->startingItem($operation))] : $field->defaults();
            }
        }

        return $values;
    }

    /** @internal What an item holds its related record's key under, or null for the items of a column. */
    public function keyName(): ?string
    {
        return $this->relation?->keyName();
    }

    /** @internal The related records' column of their order. */
    public function order(): ?string
    {
        return $this->order === null ? null : self::nameOf($this->order, $this->itemColumns());
    }

    public function problems(): array
    {
        $form = $this->itemForms()[0]->form;
        $names = array_map(fn (Field $field): string => $field->name(), $form->fields);
        $label = $this->headingField();
        $acted = array_diff(array_merge([], ...array_map(fn (ClientAction $action): array => $action->fields(), $this->itemActions())), $names);

        return [...parent::problems(), ...array_keys(array_filter([
            'has an item without a field.' => $names === [],
            'shows its items as one field each, and they have '.count($names).'.' => $this->isSimple && count($names) > 1,
            'heads '.count($this->table)." columns with its table(), and an item has {$form->count()} components." => $this->table !== [] && count($this->table) !== $form->count(),
            'shows its items as a table: drop `grid()` and `simple()`.' => $this->table !== [] && ($this->grid !== null || $this->isSimple),
            "labels its items by [{$label}], which they have no field of." => $label !== null && ! in_array($label, $names, true),
            'has an action on ['.implode('], [', $acted).'], which its items have no field of.' => $acted !== [],
            'starts with fewer items than none.' => $this->defaultItems !== null && $this->defaultItems < 0,
            'starts with more items than its maxItems() takes.' => $this->defaultItems !== null && $this->maxItems !== null && $this->defaultItems > $this->maxItems,
            'keeps the order of its items in their list: drop `orderColumn()`.' => $this->order !== null && $this->relation === null,
            'edits the rows of a join table, which have no order: drop `orderColumn()`.' => $this->order !== null && $this->isJoinTable,
            'writes no related records for its hooks: start it with `Repeater::hasMany()`.' => $this->hooks !== [] && ($this->relation === null || $this->isJoinTable),
            'labels a select that only the rows of a join table have: drop `relatedLabel()`.' => $this->relatedLabel !== null && ! $this->isJoinTable,
        ]))];
    }

    /** @internal */
    public function toSchema(): Schema
    {
        $form = $this->itemForms()[0];
        // The user sees none of what a policy keeps from them.
        $names = array_map(fn (Field $field): string => $field->name(), $form->fields);
        $label = $this->headingField();
        $actions = array_values(array_filter($this->itemActions(), fn (ClientAction $action): bool => array_diff($action->fields(), $names) === []));

        return new Schema(
            $this->base(),
            $form->draw(),
            is_int($this->columns) ? Responsive::columns($this->columns) : Responsive::counts($this->columns),
            ...$this->listSchema(),
            compact: $this->isCompact ?: Absent::Property,
            defaultItems: $this->defaultItems ?? Absent::Property,
            extraItemActions: array_map(fn (ClientAction $action) => $action->toSchema(), $actions) ?: Absent::Property,
            grid: match (true) {
                $this->grid === null => Absent::Property,
                is_int($this->grid) => Responsive::columns($this->grid),
                default => Responsive::counts($this->grid),
            },
            itemLabel: $label !== null && in_array($label, $names, true) ? $label : Absent::Property,
            itemNumbers: $this->hasItemNumbers ?: Absent::Property,
            simple: $this->isSimple ?: Absent::Property,
            table: array_map(fn (TableColumn $column) => $column->toSchema(), $this->table) ?: Absent::Property,
        );
    }

    private function headingField(): ?string
    {
        return $this->itemLabel === null ? null : self::nameOf($this->itemLabel, $this->itemColumns());
    }

    /** @return list<ClientAction> */
    private function itemActions(): array
    {
        /** @var list<ClientAction> */
        return $this->extraActions === null ? [] : ($this->extraActions)($this->itemColumns());
    }

    /** @return Columns<Model|Input> */
    private function itemColumns(): Columns
    {
        return new Columns($this->itemClass());
    }

    /** @param Columns<Model|Input> $columns */
    private static function nameOf(Closure $field, Columns $columns): string
    {
        $column = $field($columns);
        assert($column instanceof Column);

        return $column->name();
    }

    /** @return class-string<Model|Input> */
    private function itemClass(): string
    {
        return $this->class ??= $this->relation === null ? throw new LogicException("The repeater [{$this->name()}] has no item class.") : $this->relation->holder()::class;
    }
}
