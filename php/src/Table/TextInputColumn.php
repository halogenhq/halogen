<?php

declare(strict_types=1);

namespace Halogen\Table;

use Halogen\Eloquent\Column as ModelColumn;
use Halogen\Eloquent\ValueKind;
use Halogen\Schema\Absent;
use Halogen\Schema\CardRole;
use Halogen\Schema\Color;
use Halogen\Schema\CustomColor;
use Halogen\Schema\CustomIcon;
use Halogen\Schema\Icon;
use Halogen\Schema\InputMode;
use Halogen\Schema\TextInputColumn as Schema;
use Halogen\Schema\TextInputType;
use Illuminate\Database\Eloquent\Model;

/** An input in each row, which writes its text or its number as the user leaves it. */
final class TextInputColumn extends EditableColumn
{
    use SummarizesValues;

    private ?InputMode $inputMode = null;

    private bool $isEmail = false;

    private bool $isNullable = false;

    private int|float|null $step = null;

    private ?string $placeholder = null;

    private ?string $prefix = null;

    private ?string $suffix = null;

    private Icon|CustomIcon|null $prefixIcon = null;

    private Icon|CustomIcon|null $suffixIcon = null;

    private Color|CustomColor|null $prefixIconColor = null;

    private Color|CustomColor|null $suffixIconColor = null;

    /** @param ModelColumn<Model, string|int|float> $column */
    public static function make(ModelColumn $column): self
    {
        return new self($column);
    }

    /** The list's search looks in the column. */
    public function searchable(): self
    {
        $this->isSearchable = true;

        return $this;
    }

    public function email(): self
    {
        $this->isEmail = true;

        return $this;
    }

    /** The keyboard that a phone shows. */
    public function inputMode(InputMode $mode): self
    {
        $this->inputMode = $mode;

        return $this;
    }

    /** What the arrows of a number step by. */
    public function step(int|float $step): self
    {
        $this->step = $step;

        return $this;
    }

    /** Writes null for an empty input. */
    public function nullable(): self
    {
        $this->isNullable = true;

        return $this;
    }

    public function placeholder(string $placeholder): self
    {
        $this->placeholder = $placeholder;

        return $this;
    }

    public function prefix(string $prefix): self
    {
        $this->prefix = $prefix;

        return $this;
    }

    public function suffix(string $suffix): self
    {
        $this->suffix = $suffix;

        return $this;
    }

    public function prefixIcon(Icon|CustomIcon $icon): self
    {
        $this->prefixIcon = $icon;

        return $this;
    }

    public function suffixIcon(Icon|CustomIcon $icon): self
    {
        $this->suffixIcon = $icon;

        return $this;
    }

    public function prefixIconColor(Color|CustomColor $color): self
    {
        $this->prefixIconColor = $color;

        return $this;
    }

    public function suffixIconColor(Color|CustomColor $color): self
    {
        $this->suffixIconColor = $color;

        return $this;
    }

    public function accepts(): array
    {
        return [ValueKind::Text, ValueKind::Number];
    }

    /** @internal */
    public function problems(): array
    {
        return [...parent::problems(), ...$this->summaryProblems(), ...array_keys(array_filter([
            'has email(), and its column holds a number.' => $this->isEmail && $this->holdsNumber(),
            'has step(), and its column holds text.' => $this->step !== null && ! $this->holdsNumber(),
        ]))];
    }

    /** @internal */
    public function toSchema(CardRole|Absent $card): Schema
    {
        // A decimal travels as text, whose digits a number would round.
        $isDecimal = str_starts_with((string) $this->cast(), 'decimal');

        return new Schema(
            $this->base($card),
            inputMode: $this->inputMode ?? ($isDecimal ? InputMode::Decimal : Absent::Property),
            nullable: $this->isNullable ?: Absent::Property,
            placeholder: $this->placeholder ?? Absent::Property,
            prefix: $this->prefix ?? Absent::Property,
            prefixIcon: $this->prefixIcon ?? Absent::Property,
            prefixIconColor: $this->prefixIconColor ?? Absent::Property,
            step: $this->step ?? Absent::Property,
            suffix: $this->suffix ?? Absent::Property,
            suffixIcon: $this->suffixIcon ?? Absent::Property,
            suffixIconColor: $this->suffixIconColor ?? Absent::Property,
            summarizers: $this->summaries(),
            type: match (true) {
                $this->isEmail => TextInputType::Email,
                $this->holdsNumber() && ! $isDecimal => TextInputType::Number,
                default => Absent::Property,
            },
            withoutOptimistic: $this->shownWithoutOptimistic(),
        );
    }

    private function holdsNumber(): bool
    {
        return ValueKind::ofCast((string) $this->cast()) === ValueKind::Number;
    }

    private function cast(): ?string
    {
        return $this->column instanceof ModelColumn ? $this->column->cast() : null;
    }
}
