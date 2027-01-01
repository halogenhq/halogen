<?php

declare(strict_types=1);

namespace Halogen\Form;

use Closure;
use Halogen\Action\FormAction;
use Halogen\Action\Input;
use Halogen\Action\Item;
use Halogen\Eloquent\Column;
use Halogen\Eloquent\ValueKind;
use Halogen\Http\Catalog;
use Halogen\RichContent\MergeTags;
use Halogen\Schema\Absent;
use Halogen\Schema\Autocapitalize;
use Halogen\Schema\Autocomplete;
use Halogen\Schema\CustomIcon;
use Halogen\Schema\Icon;
use Halogen\Schema\InputMode;
use Halogen\Schema\MaskMoney;
use Halogen\Schema\MaskPattern;
use Halogen\Schema\MergeTag;
use Halogen\Schema\MoneyMask;
use Halogen\Schema\TextInput as Schema;
use Halogen\Schema\TextInputType;
use Halogen\Support\Codes;
use Illuminate\Database\Eloquent\Model;
use Illuminate\Support\Arr;
use Illuminate\Support\Str;

final class TextInput extends Field
{
    use TakesText;

    // Filament's pattern of a phone number.
    private const string TEL = '/^[+]*[(]{0,1}[0-9]{1,4}[)]{0,1}[-\s\.\/0-9]*$/D';

    private ?InputMode $inputMode = null;

    private bool $isEmail = false;

    private bool $isPassword = false;

    public private(set) bool $isCurrentPassword = false;

    private bool $isRevealable = false;

    private int|float|null $minValue = null;

    private int|float|null $maxValue = null;

    private int|float|null $step = null;

    private int|float|null $multipleOf = null;

    // The setters that compare it with another field's number.
    /** @var array<string, Column<Model|Input, mixed>> */
    private array $compared = [];

    private ?string $prefix = null;

    private ?string $suffix = null;

    private Icon|CustomIcon|null $prefixIcon = null;

    private Icon|CustomIcon|null $suffixIcon = null;

    private ?string $currency = null;

    /** @var Column<Model|Input, string|null>|FieldValue|null */
    private Column|FieldValue|null $currencyFrom = null;

    private bool $isInMinorUnits = false;

    private ?string $mask = null;

    private ?MoneyMask $moneyMask = null;

    private bool $isCopyable = false;

    /** @var array<string, string> */
    private array $mergeTags = [];

    private ?Autocomplete $autocomplete = null;

    private ?Autocapitalize $autocapitalize = null;

    /** @var list<string> */
    private array $datalist = [];

    /** @param Column<Model|Input, string|int|float|array<string, string>> $column A list of texts by language is for translatable() alone. */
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

        return $this;
    }

    /**
     * Takes an amount in the currency that another field of the form holds, as an ISO 4217 code, which the input follows
     * as the user changes it. The amount itself stays as it is. While the field has no value, the amount is in the
     * currency of `money()`, or a plain number without one. An item's input takes `outerField()` too, for a field of the
     * form around it.
     *
     * @param  Column<Model|Input, string|null>|FieldValue  $field
     */
    public function moneyFrom(Column|FieldValue $field): self
    {
        $this->currencyFrom = $field;

        return $this;
    }

    /** @internal */
    public function currencyField(): ?string
    {
        return $this->currencyFrom?->name();
    }

    /**
     * Edits the amount of a column that counts the minor unit of the currency, as one that it keeps in cents: the input
     * shows 1999 as 19.99 in US dollars, as 1,999 in yen and as 1.999 in Kuwaiti dinars, and submits what the user types
     * as the column counts it, rounded to a whole unit. The bounds, the step and the default count the minor unit too.
     * The arrows step by one of the currency, unless `step()` says otherwise. Beside `moneyFrom()`, keep a bound of zero
     * alone, since any other is another amount in each currency.
     */
    public function minorUnits(): self
    {
        $this->isInMinorUnits = true;

        return $this;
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

    /**
     * Adds a menu that inserts these, each tag's label by its name, as the subject of an email takes them. The column
     * holds a tag as the text `{{ name }}`, which `MergeTags::fill()` fills. The form refuses any other tag.
     *
     * @param  array<string, string>  $tags
     */
    public function mergeTags(array $tags): self
    {
        $this->mergeTags = $tags;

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

    /**
     * Takes the password of the user who saves the form, five tries a minute, and never writes it. Require it too, since
     * a blank one isn't checked:
     *
     *     TextInput::make($user->input('current_password'))->password()->currentPassword()->required()
     *
     * A user who has no password that the panel takes doesn't see it. Where the form requires it, they confirm that it's them.
     */
    public function currentPassword(): self
    {
        $this->isCurrentPassword = true;
        $this->autocomplete = Autocomplete::CurrentPassword;

        return $this;
    }

    /** Takes the value that the form's `{name}_confirmation` field has, which an `input()` of the form is. */
    public function confirmed(): self
    {
        return $this->beside(
            new Column($this->column->model(), "{$this->name()}_confirmation", isInput: true),
            RuleKind::Confirmed,
            static fn (mixed $own, mixed $other): bool => $own !== $other,
        );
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

    /** Takes a multiple of the number, which the input's arrows step by unless `step()` says otherwise. */
    public function multipleOf(int|float $number): self
    {
        $this->multipleOf = $number;

        return $this;
    }

    /**
     * Takes a number greater than another field's, which leaves it free while it has none.
     *
     * @param  Column<Model|Input, int|float|string>  $column
     */
    public function gt(Column $column): self
    {
        return $this->comparedWith($column, RuleKind::Gt, static fn (int $order): bool => $order > 0);
    }

    /** @param Column<Model|Input, int|float|string> $column */
    public function gte(Column $column): self
    {
        return $this->comparedWith($column, RuleKind::Gte, static fn (int $order): bool => $order >= 0);
    }

    /** @param Column<Model|Input, int|float|string> $column */
    public function lt(Column $column): self
    {
        return $this->comparedWith($column, RuleKind::Lt, static fn (int $order): bool => $order < 0);
    }

    /** @param Column<Model|Input, int|float|string> $column */
    public function lte(Column $column): self
    {
        return $this->comparedWith($column, RuleKind::Lte, static fn (int $order): bool => $order <= 0);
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

    /**
     * Adds an action inside the input's box, before the text.
     *
     * @param  Item|class-string<FormAction<*, *>>  $action
     */
    public function prefixAction(Item|string $action): self
    {
        $this->prefixActions[] = $action;

        return $this;
    }

    /**
     * Adds an action inside the input's box, after the text.
     *
     * @param  Item|class-string<FormAction<*, *>>  $action
     */
    public function suffixAction(Item|string $action): self
    {
        $this->suffixActions[] = $action;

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
        return match (true) {
            $this->isTranslatable => [ValueKind::Json],
            $this->isPassword => [ValueKind::Text],
            default => [ValueKind::Text, ValueKind::Number],
        };
    }

    /** @internal */
    public function toSchema(): Schema
    {
        return new Schema(
            $this->base(),
            autocapitalize: $this->autocapitalize ?? Absent::Property,
            autocomplete: $this->autocomplete ?? Absent::Property,
            copyable: $this->isCopyable ?: Absent::Property,
            currency: $this->currency ?? Absent::Property,
            currencyFrom: $this->currencyField() ?? Absent::Property,
            datalist: $this->datalist ?: Absent::Property,
            inputMode: $this->mode() ?? Absent::Property,
            mask: match (true) {
                $this->mask !== null => new MaskPattern($this->mask),
                $this->moneyMask !== null => new MaskMoney($this->moneyMask),
                default => Absent::Property,
            },
            maxLength: $this->maxLength ?? Absent::Property,
            maxValue: $this->maxValue ?? Absent::Property,
            mergeTags: array_map(fn (string $label, string|int $name): MergeTag => new MergeTag($label, (string) $name), array_values($this->mergeTags), array_keys($this->mergeTags)) ?: Absent::Property,
            minLength: $this->minLength ?? Absent::Property,
            minValue: $this->minValue ?? Absent::Property,
            minorUnits: $this->isInMinorUnits ? true : Absent::Property,
            nullable: $this->isNullable ? true : Absent::Property,
            pattern: $this->pattern(...($this->mask === null ? [] : ['^'.$this->maskPattern('\u').'$'])) ?? Absent::Property,
            prefix: $this->prefix ?? Absent::Property,
            prefixIcon: $this->prefixIcon ?? Absent::Property,
            revealable: $this->isRevealable ? true : Absent::Property,
            step: $this->step ?? $this->multipleOf ?? Absent::Property,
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

    /** @internal */
    public function validationRules(): array
    {
        // Laravel's `integer` refuses a zero in front, which a text such as a postal code keeps.
        $isText = $this->inputMode === InputMode::Numeric && $this->kind() !== ValueKind::Number;

        return [
            match ($this->mode()) {
                InputMode::Numeric => $isText ? $this->refuseOtherThanDigits(...) : 'integer',
                InputMode::Decimal => 'numeric',
                default => 'string',
            },
            // Laravel bounds a text's length unless a rule says that it is a number.
            ...($isText && ($this->minValue !== null || $this->maxValue !== null) ? ['numeric'] : []),
            ...match (true) {
                $this->isEmail => ['email'],
                $this->inputMode === InputMode::Tel => ['regex:'.self::TEL],
                $this->inputMode === InputMode::Url => ['url:http,https'],
                default => [],
            },
            ...($this->mask === null ? [] : ['regex:/^'.$this->maskPattern('\x').'$/uD']),
            ...$this->lengthRules($this->isNumber()),
            ...($this->mergeTags === [] ? [] : [$this->refuseUnknownMergeTags(...)]),
            ...($this->minValue === null ? [] : ["min:{$this->minValue}"]),
            ...($this->maxValue === null ? [] : ["max:{$this->maxValue}"]),
            ...($this->multipleOf === null ? [] : ["multiple_of:{$this->multipleOf}"]),
        ];
    }

    /** @internal */
    public function messages(): array
    {
        $bounds = $this->isInMinorUnits ? array_filter([
            "{$this->name()}.min" => $this->minValue === null ? null : $this->refusal(RuleKind::Min, ['min' => (string) $this->minValue], '.numeric'),
            "{$this->name()}.max" => $this->maxValue === null ? null : $this->refusal(RuleKind::Max, ['max' => (string) $this->maxValue], '.numeric'),
            "{$this->name()}.multiple_of" => $this->multipleOf === null ? null : $this->refusal(RuleKind::MultipleOf, ['value' => (string) $this->multipleOf]),
        ]) : [];

        return [...parent::messages(), ...$bounds];
    }

    /** @internal */
    public function valueDescription(): ?string
    {
        $from = $this->currencyField();
        $unit = $from === null ? $this->currency : 'the currency in `'.str_replace(FieldValue::OUTER, '', $from).'`';

        return $this->isInMinorUnits
            ? "An amount in the smallest unit of {$unit}: 1999 is ".Codes::amount('1999', (string) $this->currency).'.'
            : null;
    }

    /** @internal */
    public function blank(): ?string
    {
        return $this->isNullable || $this->isNumber() ? null : '';
    }

    /** @internal */
    public function isWriteOnly(): bool
    {
        return $this->isPassword;
    }

    /** @internal */
    public function mayBeMissing(): bool
    {
        return $this->isCurrentPassword || parent::mayBeMissing();
    }

    protected function isScalar(mixed $value): bool
    {
        return is_string($value) || $this->isNumber() && (is_int($value) || is_float($value));
    }

    /** @internal */
    public function problems(): array
    {
        $isBounded = $this->minValue !== null || $this->maxValue !== null || $this->step !== null || $this->multipleOf !== null;
        $isNumber = $this->kind() === ValueKind::Number;
        $hasLength = $this->minLength !== null || $this->maxLength !== null;

        return [...$this->patternProblems(), ...$this->translationProblems(), ...array_keys(array_filter([
            "is text, which `minValue()`, `maxValue()`, `step()` and `multipleOf()` can't bound: use `maxLength()`, or make it `numeric()`." => $isBounded && ! $this->isNumber(),
            "is a number, which `minLength()` and `maxLength()` can't bound: use `minValue()` and `maxValue()`." => $hasLength && $isNumber,
            'is a number, which '.Arr::join($this->textRules, ', ', ' and ')." can't read." => $this->textRules !== [] && $isNumber,
            'compares numbers with '.Arr::join(array_keys($this->compared), ', ', ' and ').', and isn\'t one: make it `numeric()`.' => $this->compared !== [] && ! $this->isNumber(),
            'takes the current password without masking it: call `password()` too.' => $this->isCurrentPassword && ! $this->isPassword,
            'is a number, which `mergeTags()` can\'t fill.' => $this->mergeTags !== [] && $isNumber,
            'takes an email address, which no merge tag is: drop `email()` or `mergeTags()`.' => $this->mergeTags !== [] && $this->isEmail,
            'has a merge tag without a name.' => array_key_exists('', $this->mergeTags),
            'is a number, which `mask()` can\'t shape: use `moneyMask()`.' => $this->mask !== null && $this->isNumber(),
            'is text, which `moneyMask()` can\'t group: make it `numeric()`, or use `mask()`.' => $this->moneyMask !== null && ! $this->isNumber(),
            "has the currency [{$this->currency}], which isn't an ISO 4217 code. Use its three letters, such as EUR." => $this->currency !== null && ! Codes::isCurrency($this->currency),
            'has minorUnits() without a currency, whose digits the amount needs: call `money()` too.' => $this->isInMinorUnits && $this->currency === null,
            'bounds an amount in minor units whose currency another field holds, and 1000 is 10.00 in US dollars and 1,000 in yen. Keep a bound of zero alone, and check any other in a rule.' => $this->isInMinorUnits && $this->currencyFrom !== null
                && ((float) $this->minValue !== 0.0 || (float) $this->maxValue !== 0.0 || $this->multipleOf !== null || $this->compared !== []),
            'reveals a password that it doesn\'t mask: call `password()` too.' => $this->isRevealable && ! $this->isPassword,
            "would store a password as the user types it: cast it to 'hashed' in the model." => $this->isPassword && ! $this->isCurrentPassword && ! $this->isInput()
                && ! Str::startsWith((string) $this->cast(), ['hashed', 'encrypted']),
        ]))];
    }

    /**
     * @param  Column<Model|Input, int|float|string>  $column
     * @param  Closure(int): bool  $holds
     */
    private function comparedWith(Column $column, RuleKind $kind, Closure $holds): self
    {
        $this->compared["{$kind->value}()"] = $column;

        return $this->beside($column, $kind, static function (mixed $own, mixed $other) use ($holds): bool {
            $order = Condition::order($own, $other);

            return $order !== null && ! $holds($order);
        }, form: '.numeric');
    }

    /** An amount in minor units says a bound as the amount that the input shows. */
    protected function refusal(RuleKind $kind, array $replace = [], string $form = ''): string
    {
        $isBound = in_array($kind, [RuleKind::Min, RuleKind::Max, RuleKind::MultipleOf, RuleKind::Gt, RuleKind::Gte, RuleKind::Lt, RuleKind::Lte], true);
        foreach ($this->isInMinorUnits && $this->currencyFrom === null && $isBound ? array_intersect_key($replace, ['min' => 0, 'max' => 0, 'value' => 0]) : [] as $name => $bound) {
            $replace[$name] = Codes::amount((string) $bound, (string) $this->currency) ?? $bound;
        }

        return parent::refusal($kind, $replace, $form);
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
            $this->kind() !== ValueKind::Number => $this->currency === null && $this->currencyFrom === null ? null : InputMode::Decimal,
            Str::startsWith((string) $this->cast(), 'int') => InputMode::Numeric,
            default => InputMode::Decimal,
        };
    }

    private function refuseUnknownMergeTags(string $attribute, mixed $value, Closure $fail): void
    {
        $unknown = is_string($value) ? MergeTags::firstUnknown($value, array_map(strval(...), array_keys($this->mergeTags))) : null;
        if ($unknown !== null) {
            $fail(Catalog::current()->message('validation.merge_tag', ['tag' => "{{ {$unknown} }}"]));
        }
    }

    private function refuseOtherThanDigits(string $attribute, mixed $value, Closure $fail): void
    {
        if (! is_scalar($value) || preg_match('/^\s*[+-]?[0-9]+\s*$/D', (string) $value) !== 1) {
            $fail($this->refusal(RuleKind::Integer));
        }
    }

    /** @internal */
    public function isNumber(): bool
    {
        return in_array($this->mode(), [InputMode::Numeric, InputMode::Decimal], true);
    }

    private function isDecimal(): bool
    {
        return Str::startsWith((string) $this->cast(), 'decimal');
    }
}
