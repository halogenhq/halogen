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
use Illuminate\Support\Str;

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
            if (! is_array($value) || $this->isReorderable && (! array_is_list($value) || ! array_all($value, self::isPair(...)))) {
                $fail(Catalog::current()->message('validation.invalid'));
            }
        }];
    }

    /** @internal */
    public function rulesBeside(SubmittedForm $form): array
    {
        return [...parent::rulesBeside($form), function (string $attribute, mixed $value, Closure $fail) use ($form): void {
            $held = $this->held($form->kept);
            if (! array_all($this->pairs($value), fn (array $pair): bool => is_string($pair[1]) || self::heldAs($pair, $held) !== null)) {
                $fail(Catalog::current()->message('validation.invalid'));
            }
        }];
    }

    /**
     * The pairs that the browser sent, each that the record holds as it holds it: a number stays one while its text is the
     * same.
     *
     * @internal
     *
     * @param  list<array<string, mixed>>  $kept
     */
    public function withHeld(mixed $value, array $kept): mixed
    {
        $held = $this->held($kept);
        if (! is_array($value) || $held === []) {
            return $value;
        }

        return $this->isReorderable
            ? array_map(fn (mixed $pair): mixed => self::isPair($pair) ? self::heldAs($pair, $held) ?? $pair : $pair, $value)
            : array_combine(array_keys($value), array_map(fn (mixed $one, int|string $key): mixed => (self::heldAs([$key, $one], $held) ?? [$key, $one])[1], $value, array_keys($value)));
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

    /** @phpstan-assert-if-true array{string, mixed} $pair */
    private static function isPair(mixed $pair): bool
    {
        return is_array($pair) && array_is_list($pair) && count($pair) === 2 && is_string($pair[0]);
    }

    /** @return list<array{array-key, mixed}> */
    private function pairs(mixed $value): array
    {
        return match (true) {
            ! is_array($value) => [],
            // A record may hold an object from before the field kept an order.
            $this->isReorderable && array_is_list($value) => array_values(array_filter($value, self::isPair(...))),
            default => array_map(fn (int|string $key): array => [$key, $value[$key]], array_keys($value)),
        };
    }

    /**
     * @param  list<array<string, mixed>>  $kept
     * @return list<array{array-key, mixed}>
     */
    private function held(array $kept): array
    {
        return array_merge([], ...array_map(fn (array $values): array => $this->pairs($values[$this->name()] ?? null), $kept));
    }

    /**
     * The held pair whose value is no text and reads as the sent one's.
     *
     * @param  array{array-key, mixed}  $pair
     * @param  list<array{array-key, mixed}>  $held
     * @return array{array-key, mixed}|null
     */
    private static function heldAs(array $pair, array $held): ?array
    {
        $sent = self::text($pair[1]);

        // The keys of an object may come back in another order, and `==` would read 0250 as 250.
        $same = array_filter($held, fn (array $own): bool => (string) $own[0] === (string) $pair[0]
            && (is_array($sent) ? self::text($own[1]) == $sent : self::text($own[1]) === $sent));

        // Another item of the list may hold the text itself, which stays one.
        return is_string($pair[1]) && array_any($same, fn (array $own): bool => is_string($own[1])) ? null : array_find($same, fn (array $own): bool => ! is_string($own[1]));
    }

    /** A value as the browser sends it back, whose texts Laravel's middleware trims and turns into null when they are empty. */
    private static function text(mixed $value): mixed
    {
        return match (true) {
            is_array($value), is_object($value) => array_map(self::text(...), (array) $value),
            is_string($value) => Str::trim($value) === '' ? null : Str::trim($value),
            $value === null => null,
            default => json_encode($value, JSON_THROW_ON_ERROR),
        };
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
