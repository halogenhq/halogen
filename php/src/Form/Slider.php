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
use Halogen\Schema\Slider as Schema;
use Illuminate\Database\Eloquent\Model;
use Illuminate\Support\Collection;

final class Slider extends Field
{
    use NeedsValue;

    private bool $isRange = false;

    private int|float $minValue = 0;

    private int|float $maxValue = 100;

    private int|float|null $step = null;

    /** @param Column<Model|Input, int|float|string> $column */
    public static function make(Column $column): self
    {
        return new self($column);
    }

    /**
     * Slides a low and a high end, which the model holds as `[100, 250]`.
     *
     * @param  Column<Model|Input, array<array-key, mixed>|Collection<covariant array-key, covariant mixed>>  $column
     */
    public static function range(Column $column): self
    {
        $field = new self($column);
        $field->isRange = true;

        return $field;
    }

    public function minValue(int|float $value): self
    {
        $this->minValue = $value;

        return $this;
    }

    public function maxValue(int|float $value): self
    {
        $this->maxValue = $value;

        return $this;
    }

    /** What the thumb moves by. Only the browser checks it. */
    public function step(int|float $step): self
    {
        $this->step = $step;

        return $this;
    }

    public function accepts(): array
    {
        return [$this->isRange ? ValueKind::Json : ValueKind::Number];
    }

    /** @internal */
    public function toSchema(): Schema
    {
        return new Schema(
            $this->base(),
            maxValue: $this->maxValue,
            minValue: $this->minValue,
            nullable: $this->isNullable ?: Absent::Property,
            range: $this->isRange ?: Absent::Property,
            step: $this->step ?? Absent::Property,
        );
    }

    /** @internal */
    public function validationRules(): array
    {
        return [...$this->presence(), ...($this->isRange
            ? ['array', 'list', $this->bounds()]
            : [ModelCast::isInteger($this->cast()) ? 'integer' : 'numeric', "between:{$this->minValue},{$this->maxValue}"])];
    }

    /** @internal */
    public function isEmptyOnPage(mixed $value): bool
    {
        return parent::isEmptyOnPage($value) || $value == ($this->isRange ? [$this->minValue, $this->maxValue] : $this->minValue);
    }

    /** @internal */
    public function isNumber(): bool
    {
        return ! $this->isRange;
    }

    /** @internal */
    public function dehydrate(mixed $value): mixed
    {
        return is_array($value) ? array_map(fn (mixed $end): mixed => is_numeric($end) ? $end + 0 : $end, $value) : $value;
    }

    /** @internal */
    public function problems(): array
    {
        return array_keys(array_filter([
            "slides from {$this->minValue} to {$this->maxValue}, which leaves it no room." => $this->minValue >= $this->maxValue,
            "needs a list from the model: cast it to 'array'." => $this->isRange && ! ModelCast::isJson($this->cast()),
        ]));
    }

    /** @return Closure(string, mixed, Closure(string): mixed): void */
    private function bounds(): Closure
    {
        return function (string $attribute, mixed $value, Closure $fail): void {
            $ends = is_array($value) ? array_filter($value, is_numeric(...)) : [];
            $catalog = Catalog::current();
            match (true) {
                count($ends) !== 2 || count((array) $value) !== 2 => $fail($catalog->message('validation.invalid')),
                min($ends) < $this->minValue || max($ends) > $this->maxValue => $fail($catalog->message('validation.range_within', ['min' => (string) $this->minValue, 'max' => (string) $this->maxValue])),
                $ends[0] > $ends[1] => $fail($catalog->message('validation.range_order')),
                default => null,
            };
        };
    }
}
