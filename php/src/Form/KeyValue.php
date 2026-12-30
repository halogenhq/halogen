<?php

declare(strict_types=1);

namespace Halogen\Form;

use Closure;
use Halogen\Action\Input;
use Halogen\Eloquent\Column;
use Halogen\Eloquent\ModelCast;
use Halogen\Eloquent\ValueKind;
use Halogen\Http\Catalog;
use Halogen\Schema\Absent;
use Halogen\Schema\KeyValue as Schema;
use Halogen\Schema\Map;
use Illuminate\Contracts\Support\Arrayable;
use Illuminate\Database\Eloquent\Model;
use Illuminate\Support\Collection;

/** Edits pairs of text, which the model holds as an object, or as a list of pairs with `reorderable()`. */
final class KeyValue extends Field
{
    private ?string $keyLabel = null;

    private ?string $valueLabel = null;

    private ?string $keyPlaceholder = null;

    private ?string $valuePlaceholder = null;

    private bool $canAdd = true;

    private bool $canDelete = true;

    private bool $canEditKeys = true;

    private bool $canEditValues = true;

    private bool $isReorderable = false;

    private bool $hasReorderingButtons = true;

    /** @param Column<Model|Input, array<array-key, mixed>|Collection<covariant array-key, covariant mixed>|object> $column */
    public static function make(Column $column): self
    {
        return new self($column);
    }

    /** @param array<string> $pairs What the create page starts with. */
    public function default(array $pairs): self
    {
        return $this->setDefault($pairs);
    }

    public function keyLabel(string $label): self
    {
        $this->keyLabel = $label;

        return $this;
    }

    public function valueLabel(string $label): self
    {
        $this->valueLabel = $label;

        return $this;
    }

    public function keyPlaceholder(string $placeholder): self
    {
        $this->keyPlaceholder = $placeholder;

        return $this;
    }

    public function valuePlaceholder(string $placeholder): self
    {
        $this->valuePlaceholder = $placeholder;

        return $this;
    }

    public function withoutAdding(): self
    {
        $this->canAdd = false;

        return $this;
    }

    public function withoutDeleting(): self
    {
        $this->canDelete = false;

        return $this;
    }

    public function withoutEditingKeys(): self
    {
        $this->canEditKeys = false;

        return $this;
    }

    public function withoutEditingValues(): self
    {
        $this->canEditValues = false;

        return $this;
    }

    /** Keeps the pairs in the order that the user gives them, as `[['Outlet', 'Link']]`. No JSON object has one. */
    public function reorderable(): self
    {
        $this->isReorderable = true;

        return $this;
    }

    /** Leaves out the buttons beside a row's handle that move it up and down. */
    public function withoutReorderingButtons(): self
    {
        $this->hasReorderingButtons = false;

        return $this;
    }

    public function accepts(): array
    {
        return [ValueKind::Json];
    }

    /** @internal */
    public function toSchema(): Schema
    {
        return new Schema(
            $this->base(),
            keyLabel: $this->keyLabel ?? Absent::Property,
            keyPlaceholder: $this->keyPlaceholder ?? Absent::Property,
            reorderable: $this->isReorderable ?: Absent::Property,
            valueLabel: $this->valueLabel ?? Absent::Property,
            valuePlaceholder: $this->valuePlaceholder ?? Absent::Property,
            withoutAdding: $this->canAdd ? Absent::Property : true,
            withoutDeleting: $this->canDelete ? Absent::Property : true,
            withoutEditingKeys: $this->canEditKeys ? Absent::Property : true,
            withoutEditingValues: $this->canEditValues ? Absent::Property : true,
            withoutReorderingButtons: $this->hasReorderingButtons ? Absent::Property : true,
        );
    }

    /** @internal */
    public function validationRules(): array
    {
        return ['array', function (string $attribute, mixed $value, Closure $fail): void {
            $isPair = fn (mixed $pair): bool => is_array($pair) && array_is_list($pair) && count($pair) === 2 && array_all($pair, fn (mixed $one): bool => is_string($one));
            $isValid = is_array($value) && ($this->isReorderable ? array_is_list($value) && array_all($value, $isPair) : array_all($value, fn (mixed $one): bool => is_string($one)));
            if (! $isValid) {
                $fail(Catalog::current()->message('validation.invalid'));
            }
        }];
    }

    /** @internal */
    public function defaults(): array
    {
        return parent::defaults() + [$this->name() => []];
    }

    /** @internal */
    public function blank(): mixed
    {
        return $this->dehydrate([]);
    }

    /**
     * Laravel's middleware turns an empty text into null, in an array too.
     *
     * @internal
     */
    public function clean(mixed $value): mixed
    {
        $text = fn (mixed $one): mixed => $one ?? '';

        return is_array($value)
            ? array_map(fn (mixed $one): mixed => $this->isReorderable && is_array($one) ? array_map($text, $one) : $text($one), $value)
            : $value;
    }

    /** @internal */
    public function hydrate(mixed $value, Model $record): mixed
    {
        return is_object($value) ? get_object_vars($value) : $value ?? [];
    }

    /** @internal */
    public function encode(mixed $value): mixed
    {
        return is_array($value) && ! $this->isReorderable ? new Map($value) : $value;
    }

    /**
     * An object, since JSON would write the keys `0` and `1` as a list.
     *
     * @internal
     */
    public function dehydrate(mixed $value): mixed
    {
        return is_array($value) && ! $this->isReorderable ? (object) $value : $value;
    }

    /** @internal */
    public function problems(): array
    {
        return ModelCast::isJson($this->cast()) ? [] : ["needs an array from the model: cast it to 'array'."];
    }

    protected function hasDefault(): bool
    {
        return true;
    }

    protected function toDefault(mixed $value): mixed
    {
        return $value instanceof Arrayable ? $value->toArray() : $value;
    }
}
