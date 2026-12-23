<?php

declare(strict_types=1);

namespace Halogen\Form;

use Halogen\Action\Input;
use Halogen\Eloquent\Column;
use Halogen\Eloquent\ValueKind;
use Halogen\Schema\Absent;
use Halogen\Schema\Autocapitalize;
use Halogen\Schema\Autocomplete;
use Halogen\Schema\CustomIcon;
use Halogen\Schema\Icon;
use Halogen\Schema\InputMode;
use Halogen\Schema\MaskMoney;
use Halogen\Schema\MaskPattern;
use Halogen\Schema\MoneyMask;
use Halogen\Schema\TextInput as Schema;
use Halogen\Schema\TextInputType;
use Halogen\Support\Codes;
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

    private ?string $currency = null;

    private ?string $mask = null;

    private ?MoneyMask $moneyMask = null;

    private bool $isCopyable = false;

    private ?Autocomplete $autocomplete = null;

    private ?Autocapitalize $autocapitalize = null;

    /** @var list<string> */
    private array $datalist = [];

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

    /** Takes an amount in the currency of an ISO 4217 code, read and grouped as the page's locale does. */
    public function money(string $currency): self
    {
        $this->currency = $currency;

        return $this->numeric();
    }

    /** Takes a text of this shape: `9` stands for a digit, `a` for a letter and `*` for either, and any other character for itself. */
    public function mask(string $pattern): self
    {
        $this->mask = $pattern;

        return $this;
    }

    /** Groups an amount as the user types it. The column holds the number. */
    public function moneyMask(string $thousands = ',', string $decimal = '.', int $precision = 2): self
    {
        $this->moneyMask = new MoneyMask($decimal, $precision, $thousands);

        return $this;
    }

    /** Shows a button that copies the value. */
    public function copyable(): self
    {
        $this->isCopyable = true;

        return $this;
    }

    /** What the browser may fill in. */
    public function autocomplete(Autocomplete $token): self
    {
        $this->autocomplete = $token;

        return $this;
    }

    /** What a phone's keyboard capitalizes. */
    public function autocapitalize(Autocapitalize $autocapitalize): self
    {
        $this->autocapitalize = $autocapitalize;

        return $this;
    }

    /** Suggests values. The user may type another. */
    public function datalist(string ...$suggestions): self
    {
        $this->datalist = [...$this->datalist, ...array_values($suggestions)];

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
            autocapitalize: $this->autocapitalize ?? Absent::Property,
            autocomplete: $this->autocomplete ?? Absent::Property,
            copyable: $this->isCopyable ?: Absent::Property,
            currency: $this->currency ?? Absent::Property,
            datalist: $this->datalist ?: Absent::Property,
            inputMode: $this->mode() ?? Absent::Property,
            mask: match (true) {
                $this->mask !== null => new MaskPattern($this->mask),
                $this->moneyMask !== null => new MaskMoney($this->moneyMask),
                default => Absent::Property,
            },
            maxLength: $this->maxLength ?? Absent::Property,
            maxValue: $this->maxValue ?? Absent::Property,
            minValue: $this->minValue ?? Absent::Property,
            nullable: $this->isNullable ? true : Absent::Property,
            pattern: $this->mask === null ? Absent::Property : '^'.$this->maskPattern('\u').'$',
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
            ...($this->mask === null ? [] : ['regex:/^'.$this->maskPattern('\x').'$/uD']),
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
            'is a number, which `mask()` can\'t shape: use `moneyMask()`.' => $this->mask !== null && $this->isNumber(),
            'is text, which `moneyMask()` can\'t group: make it `numeric()`, or use `mask()`.' => $this->moneyMask !== null && ! $this->isNumber(),
            "has the currency [{$this->currency}], which isn't an ISO 4217 code." => $this->currency !== null && ! Codes::isCurrency($this->currency),
            'reveals a password that it doesn\'t mask: call `password()` too.' => $this->isRevealable && ! $this->isPassword,
            "would store a password as the user types it: cast it to 'hashed' in the model." => $this->isPassword && $this->column instanceof Column && ! $this->column->isInput()
                && ! Str::startsWith((string) $this->cast(), ['hashed', 'encrypted']),
        ]));
    }

    /** @param '\u'|'\x' $escape How the browser's pattern and PHP's each write a character by its code point. */
    private function maskPattern(string $escape): string
    {
        return implode('', array_map(fn (string $character): string => match ($character) {
            '9' => '[0-9]',
            'a' => '[A-Za-z]',
            '*' => '[A-Za-z0-9]',
            default => sprintf('%s{%x}', $escape, mb_ord($character)),
        }, mb_str_split((string) $this->mask)));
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
