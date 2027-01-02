<?php

declare(strict_types=1);

namespace Halogen\Form;

use Closure;
use Halogen\Eloquent\Column;
use Halogen\Eloquent\Columns;
use Halogen\Eloquent\RelatedColumn;
use Halogen\Eloquent\Relation;
use Halogen\Http\Catalog;
use Halogen\I18n\Words;
use Halogen\Relations\ManagedResource;
use Halogen\Schema\Component;
use Halogen\Schema\LayoutRelationship;
use Halogen\Schema\Operation;
use Halogen\Support\Name;
use Illuminate\Database\Eloquent\Model;
use Illuminate\Database\Eloquent\Relations\BelongsTo;
use Illuminate\Database\Eloquent\Relations\HasOne;
use Illuminate\Support\Str;
use LogicException;

/**
 * The one record that a layout edits, or the row that links a relation manager's record to its owner. The form takes it as
 * one field, whose value holds those of the record's fields by name, or null where there is none.
 *
 * @internal
 */
final class RelatedRecord extends ListField
{
    public const string JOIN_ROW = 'join_row';

    /** @var RelatedColumn<*, mixed>|null */
    public private(set) ?RelatedColumn $relation = null;

    /** The relation manager whose join table holds the row. */
    public private(set) ?ManagedResource $manager = null;

    private ?Closure $components = null;

    private ?ItemForm $form = null;

    /**
     * @template T of Model
     *
     * @param  Relation<BelongsTo<T, covariant Model>|HasOne<T, covariant Model>>  $relation
     * @param  Closure(Columns<T>): list<Field|FormComponent>  $components
     */
    public static function of(Relation $relation, Closure $components): self
    {
        $column = new RelatedColumn($relation->model(), $relation->name(), $relation->relationType(), '');
        $field = new self($column);
        [$field->relation, $field->components] = [$column, $components];

        return $field;
    }

    /** @param class-string<Model> $pivot */
    public static function ofJoinRow(ManagedResource $manager, string $pivot, Form $form): self
    {
        $field = new self(new Column($pivot, self::JOIN_ROW));
        [$field->manager, $field->form] = [$manager, new ItemForm($form, $pivot, isOne: true)];

        return $field->label(Words::text((new Name(class_basename($pivot)))->label()))->hiddenOn(Operation::Create);
    }

    public function name(): string
    {
        return $this->relation === null ? parent::name() : Str::snake($this->relation->relation());
    }

    /** Whether the form's record holds the key of the related one, which is written first. */
    public function isBelongsTo(): bool
    {
        return is_a((string) $this->relation?->relationType(), BelongsTo::class, true);
    }

    /** The column of the form's record that holds the related one's key. */
    public function foreignKey(): string
    {
        return $this->relation?->belongsTo()->getForeignKeyName() ?? throw new LogicException("[{$this->name()}] is of no relation.");
    }

    public function isJson(): bool
    {
        return false;
    }

    public function itemForms(): array
    {
        return [$this->recordForm()];
    }

    public function itemForm(mixed $item): ?ItemForm
    {
        return self::isRecord($item) ? $this->recordForm() : null;
    }

    public function itemsIn(mixed $value): array
    {
        return is_array($value) ? [$value] : [];
    }

    public function withItems(array $items): mixed
    {
        return $items[0] ?? null;
    }

    public function map(array $items, Closure $change, bool $keepsOthers = false): array
    {
        $form = $this->itemForm($items);
        if ($form === null) {
            return $keepsOthers ? $items : [];
        }

        /** @var array<string, mixed> $items */
        return $form->with($items, $change($form->values($items), $form, 0));
    }

    public function defaults(): array
    {
        return [$this->name() => array_merge([], ...array_map(fn (Field $field): array => $field->defaults(), $this->recordForm()->fields))];
    }

    public function blank(): mixed
    {
        return null;
    }

    public function hydrate(mixed $value, Model $record): mixed
    {
        // The related record filled its own fields.
        return is_array($value) ? $value : null;
    }

    public function encode(mixed $value): mixed
    {
        if (! is_array($value)) {
            return null;
        }
        $values = $this->map($value, fn (array $values, ItemForm $form): array => self::each($form->fields, $values, fn (Field $field, mixed $one): mixed => $field->encode($one)));

        return $values === [] ? (object) [] : $values;
    }

    public function validationRules(): array
    {
        return [function (string $attribute, mixed $value, Closure $fail): void {
            if (! self::isRecord($value)) {
                $fail(Catalog::current()->message('validation.invalid', ['attribute' => $this->attribute()]));
            }
        }];
    }

    public function lock(): static
    {
        array_map(fn (Field $field): Field => $field->lock(), $this->recordForm()->fields);

        return parent::lock();
    }

    public function problems(): array
    {
        return $this->recordForm()->form->fields === [] ? ['has no field.'] : [];
    }

    /** @return list<Component> Those of its fields that the user sees, which the layout holds. */
    public function draw(): array
    {
        return $this->recordForm()->draw();
    }

    public function relationship(): LayoutRelationship
    {
        return new LayoutRelationship(
            key: (string) $this->recordForm()->key,
            label: $this->resolvedLabel(),
            name: $this->name(),
            disabledWhen: $this->base()->disabledWhen,
        );
    }

    public function toSchema(): Component
    {
        throw new LogicException("The layout of [{$this->name()}] draws its fields.");
    }

    private static function isRecord(mixed $value): bool
    {
        return is_array($value) && ($value === [] || ! array_is_list($value));
    }

    private function recordForm(): ItemForm
    {
        if ($this->form !== null) {
            return $this->form;
        }
        $relation = $this->relation ?? throw new LogicException("[{$this->name()}] is of no relation.");
        $related = $relation->holder();
        assert($this->components !== null);
        /** @var list<Field|FormComponent> $components */
        $components = ($this->components)(new Columns($related::class));

        return $this->form = new ItemForm(Form::make($components), $related::class, key: $related->getKeyName(), isOne: true);
    }
}
