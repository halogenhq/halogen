<?php

declare(strict_types=1);

namespace Halogen\Form;

use Closure;
use Halogen\Action\Input;
use Halogen\Action\InputClass;
use Halogen\Eloquent\ModelCast;
use Halogen\Eloquent\ValueKind;
use Halogen\Http\Catalog;
use Halogen\Schema\Absent;
use Illuminate\Contracts\Support\Arrayable;
use Illuminate\Database\Eloquent\Model;
use Symfony\Component\HttpKernel\Exception\HttpException;

/**
 * A field whose value is a list of items that each fill a form.
 *
 * @internal
 */
abstract class ListField extends Field
{
    protected ?int $minItems = null;

    protected ?int $maxItems = null;

    private int $maxItemsForProcessing = 500;

    private ?string $addActionLabel = null;

    private bool $addsBetween = false;

    private bool $allowsAdding = true;

    private bool $allowsDeleting = true;

    protected bool $allowsReordering = true;

    private bool $hasReorderingButtons = false;

    private bool $confirmsDeleting = false;

    private bool $isCloneable = false;

    private bool $isCollapsible = false;

    private bool $isCollapsed = false;

    /** @return list<ItemForm> */
    abstract public function itemForms(): array;

    /**
     * The form of an item that a browser or the record holds, or null for one of no form.
     *
     * @internal
     */
    abstract public function itemForm(mixed $item): ?ItemForm;

    /**
     * The items that a value of the field holds.
     *
     * @internal
     *
     * @return array<array-key, mixed>
     */
    public function itemsIn(mixed $value): array
    {
        return is_array($value) ? $value : [];
    }

    /**
     * The value that holds these items.
     *
     * @internal
     *
     * @param  array<array-key, mixed>  $items
     */
    public function withItems(array $items): mixed
    {
        return $items;
    }

    public function minItems(int $count): static
    {
        $this->minItems = $count;

        return $this;
    }

    public function maxItems(int $count): static
    {
        $this->maxItems = $count;

        return $this;
    }

    /** Answers a longer list with a 413 before it reads an item of it. It's 500 unless set. */
    public function maxItemsForProcessing(int $count): static
    {
        $this->maxItemsForProcessing = $count;

        return $this;
    }

    public function addActionLabel(string $label): static
    {
        $this->addActionLabel = $label;

        return $this;
    }

    /** Puts a button between two items, which adds one there. */
    public function addBetween(): static
    {
        $this->addsBetween = true;

        return $this;
    }

    /** Takes the button that adds an item away. A request may still send one: a policy or a rule refuses it. */
    public function withoutAdding(): static
    {
        $this->allowsAdding = false;

        return $this;
    }

    public function withoutDeleting(): static
    {
        $this->allowsDeleting = false;

        return $this;
    }

    public function withoutReordering(): static
    {
        $this->allowsReordering = false;

        return $this;
    }

    /** Moves an item with buttons too, as well as by its handle. */
    public function reorderableWithButtons(): static
    {
        $this->allowsReordering = $this->hasReorderingButtons = true;

        return $this;
    }

    public function requiresDeleteConfirmation(): static
    {
        $this->confirmsDeleting = true;

        return $this;
    }

    /** Lets the user add a copy of an item after it. */
    public function cloneable(): static
    {
        $this->isCloneable = true;

        return $this;
    }

    public function collapsible(): static
    {
        $this->isCollapsible = true;

        return $this;
    }

    /** Starts the items collapsed. One with an error opens. */
    public function collapsed(): static
    {
        $this->isCollapsible = $this->isCollapsed = true;

        return $this;
    }

    public function accepts(): array
    {
        return [ValueKind::Json];
    }

    public function defaults(): array
    {
        return parent::defaults() + [$this->name() => []];
    }

    public function blank(): mixed
    {
        return [];
    }

    /** @internal */
    public function keepsDeleted(): bool
    {
        return ! $this->allowsDeleting;
    }

    public function clean(mixed $value): mixed
    {
        if ($value === null || $value === '') {
            return $this->blank();
        }
        if (! is_array($value)) {
            return $value;
        }

        // The rules say what is wrong with an item of no form.
        return $this->map($value, fn (array $values, ItemForm $form): array => self::each($form->fields, $values, fn (Field $field, mixed $one): mixed => $field->receive($one)), keepsOthers: true);
    }

    public function hydrate(mixed $value, Model $record): mixed
    {
        $value = $value instanceof Arrayable ? $value->toArray() : $value;
        if (! is_array($value)) {
            return [];
        }
        if (! $this->isJson()) {
            // Each related record filled its own item.
            return $this->map(array_values($value), fn (array $values): array => $values);
        }
        $shown = fn (ItemForm $form): array => array_values(array_filter($form->fields, fn (Field $field): bool => ! $field->isWriteOnly()));

        return $this->map(array_values($value), fn (array $values, ItemForm $form): array => [
            ...array_intersect_key($values, array_flip(self::namesOfFiles($form->fields))),
            ...self::each($shown($form), $values, fn (Field $field, mixed $one): mixed => $field->fill($one, $record)),
        ]);
    }

    public function encode(mixed $value): mixed
    {
        if (! is_array($value)) {
            return $value;
        }

        // An empty block's data is an object, which PHP would write as a list.
        return array_map(
            fn (mixed $item): mixed => is_array($item) ? array_map(fn (mixed $part): mixed => $part === [] && array_key_exists('type', $item) && $this->itemForm($item)?->block !== null ? (object) [] : $part, $item) : $item,
            $this->map($value, fn (array $values, ItemForm $form): array => self::each($form->fields, $values, fn (Field $field, mixed $one): mixed => $field->encode($one))),
        );
    }

    public function dehydrate(mixed $value): mixed
    {
        return is_array($value)
            ? $this->map($value, fn (array $values, ItemForm $form): array => self::each(
                array_values(array_filter($form->fields, fn (Field $field): bool => ! $field->isWriteOnly() || ! $field->isLeftBlank($values[$field->name()] ?? null))),
                $values,
                fn (Field $field, mixed $one): mixed => self::typed($form, $field, $field->storeOrBlank($one)),
            ))
            : $value;
    }

    // No cast of a model gives an item's value the type of its class, such as a record's key.
    private static function typed(ItemForm $form, Field $field, mixed $value): mixed
    {
        $held = is_scalar($value) && is_a($form->class, Input::class, true) ? InputClass::held($form->class, $field->name(), $value) : null;

        return is_scalar($held) ? $held : $value;
    }

    public function validationRules(): array
    {
        return [
            'array',
            'list',
            ...($this->minItems === null ? [] : ["min:{$this->minItems}"]),
            ...($this->maxItems === null ? [] : ["max:{$this->maxItems}"]),
        ];
    }

    /**
     * Changes the values of each item.
     *
     * @internal
     *
     * @param  array<array-key, mixed>  $items
     * @param  Closure(array<string, mixed>, ItemForm, int|string): array<string, mixed>  $change
     * @param  bool  $keepsOthers  Keeps an item of no form as it is, rather than as one without values.
     * @return array<array-key, mixed>
     */
    public function map(array $items, Closure $change, bool $keepsOthers = false): array
    {
        if (count($items) > $this->maxItemsForProcessing) {
            throw new HttpException(413, Catalog::current()->message('validation.too_many_items', ['attribute' => $this->attribute(), 'max' => $this->maxItemsForProcessing]));
        }
        foreach ($items as $index => $item) {
            $form = $this->itemForm($item);
            if ($form !== null && is_array($item)) {
                $items[$index] = $form->with($item, $change($form->values($item), $form, $index));
            } elseif (! $keepsOthers) {
                $items[$index] = is_array($item) && is_string($item['type'] ?? null) ? ['type' => $item['type'], 'data' => (object) []] : (object) [];
            }
        }

        return $items;
    }

    public function problems(): array
    {
        return array_keys(array_filter([
            'takes a count under zero.' => array_any([$this->minItems, $this->maxItems], fn (?int $count): bool => $count !== null && $count < 0) || $this->maxItemsForProcessing < 1,
            'takes more items than its maxItemsForProcessing() reads.' => $this->maxItems !== null && $this->maxItems > $this->maxItemsForProcessing,
            'takes fewer items at most than its minItems().' => $this->minItems !== null && $this->maxItems !== null && $this->maxItems < $this->minItems,
            "needs a list from the model: cast its column to 'array'." => $this->isJson() && ! ModelCast::isJson($this->cast()),
        ]));
    }

    /** @internal Whether a column of the model holds the items. */
    public function isJson(): bool
    {
        return true;
    }

    /** @return array{addActionLabel: string|Absent, addBetween: true|Absent, cloneable: true|Absent, collapsed: true|Absent, collapsible: true|Absent, maxItems: int|Absent, minItems: int|Absent, reorderableWithButtons: true|Absent, requiresDeleteConfirmation: true|Absent, withoutAdding: true|Absent, withoutDeleting: true|Absent, withoutReordering: true|Absent} */
    protected function listSchema(): array
    {
        $flag = fn (bool $isSet): true|Absent => $isSet ?: Absent::Property;

        return [
            'addActionLabel' => $this->addActionLabel ?? Absent::Property,
            'addBetween' => $flag($this->addsBetween),
            'cloneable' => $flag($this->isCloneable),
            'collapsed' => $flag($this->isCollapsed),
            'collapsible' => $flag($this->isCollapsible),
            'maxItems' => $this->maxItems ?? Absent::Property,
            'minItems' => $this->minItems ?? Absent::Property,
            'reorderableWithButtons' => $flag($this->hasReorderingButtons),
            'requiresDeleteConfirmation' => $flag($this->confirmsDeleting),
            'withoutAdding' => $flag(! $this->allowsAdding),
            'withoutDeleting' => $flag(! $this->allowsDeleting),
            'withoutReordering' => $flag(! $this->allowsReordering),
        ];
    }

    /**
     * The columns that keep the names of the fields' files, which the server alone writes.
     *
     * @internal
     *
     * @param  list<Field>  $fields
     * @return list<string>
     */
    public static function namesOfFiles(array $fields): array
    {
        return array_values(array_filter(array_map(fn (Field $field): ?string => $field instanceof FileUpload ? $field->names?->name() : null, $fields), is_string(...)));
    }

    /**
     * The values of the fields alone, each changed.
     *
     * @param  list<Field>  $fields
     * @param  array<string, mixed>  $values
     * @param  Closure(Field, mixed): mixed  $change
     * @return array<string, mixed>
     */
    protected static function each(array $fields, array $values, Closure $change): array
    {
        $changed = [];
        foreach ($fields as $field) {
            if (array_key_exists($field->name(), $values)) {
                $changed[$field->name()] = $change($field, $values[$field->name()]);
            }
        }

        return $changed;
    }
}
