<?php

declare(strict_types=1);

namespace Halogen\Form;

use Halogen\Action\Input;
use Halogen\Eloquent\Column;
use Halogen\Eloquent\ValueKind;
use Halogen\Schema\Absent;
use Halogen\Schema\CustomIcon;
use Halogen\Schema\Icon;
use Halogen\Schema\InputMode;
use Halogen\Schema\TextInput as Schema;
use Halogen\Schema\TextInputType;
use Illuminate\Database\Eloquent\Model;
use Illuminate\Support\Str;

final class TextInput extends Field
{
    use TakesText;

    // Filament's pattern of a phone number.
    private const string TEL = '/^[+]*[(]{0,1}[0-9]{1,4}[)]{0,1}[-\s\.\/0-9]*$/D';

    private ?InputMode $inputMode = null;

    private bool $isEmail = false;

    private bool $isPassword = false;

    private bool $isRevealable = false;

    private int|float|null $minValue = null;

    private int|float|null $maxValue = null;

    private int|float|null $step = null;

    private ?string $prefix = null;

    private ?string $suffix = null;

    private Icon|CustomIcon|null $prefixIcon = null;

    private Icon|CustomIcon|null $suffixIcon = null;

    /** @param Column<Model|Input, string|int|float> $column */
    public static function make(Column $column): self
    {
        return new self($column);
    }

    /** What the create page starts with. */
    public function default(string|int|float $value): self
    {
        return $this->setDefault($value);
    }

    public function email(): self
    {
        $this->isEmail = true;

        return $this;
    }

    /** Takes a phone number. */
    public function tel(): self
    {
        $this->inputMode = InputMode::Tel;

        return $this;
    }

    /** Takes an http or https URL. */
    public function url(): self
    {
        $this->inputMode = InputMode::Url;

        return $this;
    }

    /** Takes a number, as a column that the model casts to one always does. */
    public function numeric(): self
    {
        $this->inputMode = InputMode::Decimal;

        return $this;
    }

    /** Takes a whole number, as a column that the model casts to one always does. */
    public function integer(): self
    {
        $this->inputMode = InputMode::Numeric;

        return $this;
    }

    /** Masks the input. No page carries the record's value, and a blank one keeps it. */
    public function password(): self
    {
        $this->isPassword = true;

        return $this;
    }

    public function revealable(): self
    {
        $this->isRevealable = true;

        return $this;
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

    /** What the input's arrows step by. Only the browser checks it. */
    public function step(int|float $step): self
    {
        $this->step = $step;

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

    public function accepts(): array
    {
        return $this->isPassword ? [ValueKind::Text] : [ValueKind::Text, ValueKind::Number];
    }

    public function toSchema(): Schema
    {
        return new Schema(
            $this->base(),
            inputMode: $this->mode() ?? Absent::Property,
            maxLength: $this->maxLength ?? Absent::Property,
            maxValue: $this->maxValue ?? Absent::Property,
            minValue: $this->minValue ?? Absent::Property,
            nullable: $this->isNullable ? true : Absent::Property,
            prefix: $this->prefix ?? Absent::Property,
            prefixIcon: $this->prefixIcon ?? Absent::Property,
            revealable: $this->isRevealable ? true : Absent::Property,
            step: $this->step ?? Absent::Property,
            suffix: $this->suffix ?? Absent::Property,
            suffixIcon: $this->suffixIcon ?? Absent::Property,
            type: match (true) {
                $this->isPassword => TextInputType::Password,
                $this->isEmail => TextInputType::Email,
                // A decimal stays text, which holds digits that a browser's number would round.
                $this->kind() === ValueKind::Number && ! $this->isDecimal() => TextInputType::Number,
                default => Absent::Property,
            },
        );
    }

    public function rules(): array
    {
        return [
            match ($this->mode()) {
                InputMode::Numeric => 'integer',
                InputMode::Decimal => 'numeric',
                default => 'string',
            },
            ...match (true) {
                $this->isEmail => ['email'],
                $this->inputMode === InputMode::Tel => ['regex:'.self::TEL],
                $this->inputMode === InputMode::Url => ['url:http,https'],
                default => [],
            },
            ...($this->maxLength === null ? [] : ["max:{$this->maxLength}"]),
            ...($this->minValue === null ? [] : ["min:{$this->minValue}"]),
            ...($this->maxValue === null ? [] : ["max:{$this->maxValue}"]),
        ];
    }

    public function blank(): ?string
    {
        return $this->isNullable || $this->isNumber() ? null : '';
    }

    public function isWriteOnly(): bool
    {
        return $this->isPassword;
    }

    public function problems(): array
    {
        $isBounded = $this->minValue !== null || $this->maxValue !== null || $this->step !== null;

        return array_keys(array_filter([
            "is text, which `minValue()`, `maxValue()` and `step()` can't bound: use `maxLength()`, or make it `numeric()`." => $isBounded && ! $this->isNumber(),
            "is a number, which `maxLength()` can't bound: use `maxValue()`." => $this->maxLength !== null && $this->isNumber(),
            'reveals a password that it doesn\'t mask: call `password()` too.' => $this->isRevealable && ! $this->isPassword,
            "would store a password as the user types it: cast it to 'hashed' in the model." => $this->isPassword && $this->column instanceof Column && ! $this->column->isInput()
                && ! Str::startsWith((string) $this->cast(), ['hashed', 'encrypted']),
        ]));
    }

    private function mode(): ?InputMode
    {
        return $this->inputMode ?? match (true) {
            $this->kind() !== ValueKind::Number => null,
            Str::startsWith((string) $this->cast(), 'int') => InputMode::Numeric,
            default => InputMode::Decimal,
        };
    }

    private function isNumber(): bool
    {
        return in_array($this->mode(), [InputMode::Numeric, InputMode::Decimal], true);
    }

    private function isDecimal(): bool
    {
        return Str::startsWith((string) $this->cast(), 'decimal');
    }
}
