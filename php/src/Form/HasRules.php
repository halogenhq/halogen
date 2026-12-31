<?php

declare(strict_types=1);

namespace Halogen\Form;

use Brick\Math\BigDecimal;
use Closure;
use Halogen\Action\Input;
use Halogen\Eloquent\Column;
use Halogen\Http\Catalog;
use Halogen\Schema\Expr;
use Illuminate\Contracts\Validation\Rule;
use Illuminate\Contracts\Validation\ValidationRule;
use Illuminate\Database\Eloquent\Model;
use Illuminate\Database\Query\Builder;
use Stringable;

use function Illuminate\Support\enum_value;

/**
 * The rules that every field takes. Those that read another field read what the form submits, and what the record holds
 * of a field that an update leaves out.
 *
 * @internal
 *
 * @phpstan-type AnyRule string|list<mixed>|Closure|Rule|ValidationRule|Stringable
 */
trait HasRules
{
    /** @var array<Lookup> */
    public private(set) array $lookups = [];

    /**
     * The columns of the other fields that a rule reads.
     *
     * @var list<Column<Model|Input, mixed>>
     */
    public private(set) array $reads = [];

    /** @internal */
    public private(set) bool $isDistinct = false;

    /** @var list<Closure(SubmittedForm, static): AnyRule> Static ones, since a field that keeps a closure bound to itself is never released. */
    private array $rules = [];

    /** @var array<string, string> */
    private array $messages = [];

    private ?string $validationAttribute = null;

    /**
     * Adds rules of Laravel's or of your own, as `rules(['lowercase', new ValidIsbn])` does. A blank value skips them.
     *
     * @param  array<AnyRule>  $rules
     */
    public function rules(array $rules): static
    {
        array_map($this->addRule(...), $rules);

        return $this;
    }

    /** What a message calls the field, in place of its label. */
    public function validationAttribute(string $attribute): static
    {
        $this->validationAttribute = $attribute;

        return $this;
    }

    /** Replaces a rule's message, which may name the field as `:attribute`. */
    public function validationMessage(RuleKind $rule, string $message): static
    {
        $this->messages[$rule->value] = $message;

        return $this;
    }

    /** Refuses a value that another record has. */
    public function unique(): static
    {
        $this->lookups['unique'] = new Lookup(RuleKind::Unique);

        return $this;
    }

    /**
     * Refuses a value that another record has among those that the closure keeps.
     *
     * @param  Closure(Builder): mixed  $where
     */
    public function uniqueWhere(Closure $where): static
    {
        $this->lookups['unique'] = new Lookup(RuleKind::Unique, where: $where);

        return $this;
    }

    /**
     * Refuses a value that a record of another model has, as `uniqueIn((new Columns(User::class))->email)` does. It reads
     * the tenant's records alone where a resource of that model keeps to the tenant.
     *
     * @param  Column<Model, mixed>  $column
     */
    public function uniqueIn(Column $column): static
    {
        $this->lookups[] = new Lookup(RuleKind::Unique, $column);

        return $this;
    }

    /**
     * @param  Column<Model, mixed>  $column
     * @param  Closure(Builder): mixed  $where
     */
    public function uniqueInWhere(Column $column, Closure $where): static
    {
        $this->lookups[] = new Lookup(RuleKind::Unique, $column, $where);

        return $this;
    }

    /**
     * Refuses a value that no record of another model has. It reads the tenant's records as `uniqueIn()` does.
     *
     * @param  Column<Model, mixed>  $column
     */
    public function existsIn(Column $column): static
    {
        $this->lookups[] = new Lookup(RuleKind::Exists, $column);

        return $this;
    }

    /**
     * @param  Column<Model, mixed>  $column
     * @param  Closure(Builder): mixed  $where
     */
    public function existsInWhere(Column $column, Closure $where): static
    {
        $this->lookups[] = new Lookup(RuleKind::Exists, $column, $where);

        return $this;
    }

    /**
     * Requires a value while the other field has this one, in the browser and on the server. Any of the field's
     * `requiredIf()`, `requiredUnless()`, `requiredWith()`, `requiredWithout()` and `requiredIfAccepted()` requires it.
     *
     * @param  Column<Model|Input, mixed>  $column
     */
    public function requiredIf(Column $column, mixed $value): static
    {
        return $this->addRequiredWhen(field($column)->eq($value));
    }

    /** @param Column<Model|Input, mixed> $column */
    public function requiredUnless(Column $column, mixed $value): static
    {
        return $this->addRequiredWhen(field($column)->eq($value)->not());
    }

    /**
     * Requires a value while the other field has any.
     *
     * @param  Column<Model|Input, mixed>  $column
     */
    public function requiredWith(Column $column): static
    {
        return $this->addRequiredWhen(field($column)->filled());
    }

    /** @param Column<Model|Input, mixed> $column */
    public function requiredWithout(Column $column): static
    {
        return $this->addRequiredWhen(field($column)->blank());
    }

    /** @param Column<Model|Input, bool> $column */
    public function requiredIfAccepted(Column $column): static
    {
        return $this->addRequiredWhen(field($column)->isTrue());
    }

    /** Refuses a value that an earlier item of the same list has. A blank one and a false may repeat. */
    public function distinct(): static
    {
        $this->isDistinct = true;

        return $this;
    }

    /** Refuses any value. */
    public function prohibited(): static
    {
        return $this->ruleOf(static fn (SubmittedForm $submitted, self $field): Closure => static function (string $attribute, mixed $own, Closure $fail) use ($field): void {
            if (! self::isEmpty($own)) {
                $fail($field->refusal(RuleKind::Prohibited));
            }
        });
    }

    /** @param Column<Model|Input, mixed> $column */
    public function prohibitedIf(Column $column, mixed $value): static
    {
        return $this->beside($column, RuleKind::ProhibitedIf, static fn (mixed $own, mixed $other): bool => ! self::isEmpty($own) && Condition::equals($other, enum_value($value)), $value);
    }

    /** @param Column<Model|Input, mixed> $column */
    public function prohibitedUnless(Column $column, mixed $value): static
    {
        return $this->beside($column, RuleKind::ProhibitedUnless, static fn (mixed $own, mixed $other): bool => ! self::isEmpty($own) && ! Condition::equals($other, enum_value($value)), $value);
    }

    /**
     * Refuses a value in the other field while this one has any.
     *
     * @param  Column<Model|Input, mixed>  $column
     */
    public function prohibits(Column $column): static
    {
        return $this->beside($column, RuleKind::Prohibits, static fn (mixed $own, mixed $other): bool => ! self::isEmpty($own) && ! self::isEmpty($other));
    }

    /** @param Column<Model|Input, mixed> $column */
    public function same(Column $column): static
    {
        return $this->beside($column, RuleKind::Same, static fn (mixed $own, mixed $other, Field $field, ?Field $beside): bool => ! self::isSame($own, $other, $field, $beside));
    }

    /** @param Column<Model|Input, mixed> $column */
    public function different(Column $column): static
    {
        return $this->beside($column, RuleKind::Different, self::isSame(...));
    }

    /**
     * The rules that the setters above added.
     *
     * @internal
     *
     * @return list<AnyRule>
     */
    public function rulesBeside(SubmittedForm $form): array
    {
        return array_map(fn (Closure $rule): mixed => $rule($form, $this), $this->rules);
    }

    /**
     * The rules of each item of a list.
     *
     * @internal
     *
     * @return list<AnyRule>
     */
    public function itemRules(mixed $value): array
    {
        return [];
    }

    /**
     * @internal
     *
     * @return array<string, string> By the field and the rule, as Laravel's validator takes them.
     */
    public function messages(): array
    {
        return array_combine(array_map(fn (string $rule): string => "{$this->name()}.{$rule}", array_keys($this->messages)), $this->messages);
    }

    /** @internal */
    public function refuseRepeated(string $attribute, mixed $value, Closure $fail): void
    {
        $fail($this->refusal(RuleKind::Distinct));
    }

    /** @param AnyRule $rule */
    protected function addRule(string|array|Closure|Rule|ValidationRule|Stringable $rule): void
    {
        $this->ruleOf(static fn (): mixed => $rule);
    }

    /** @param Closure(SubmittedForm, static): AnyRule $rule A static one, which takes the field. */
    protected function ruleOf(Closure $rule): static
    {
        $this->rules[] = $rule;

        return $this;
    }

    /**
     * A rule that compares the field's value with another field's.
     *
     * @param  Column<Model|Input, mixed>  $column
     * @param  Closure(mixed, mixed, static, ?Field): bool  $refuses  Takes both values and both fields.
     */
    protected function beside(Column $column, RuleKind $kind, Closure $refuses, mixed $value = null, string $form = ''): static
    {
        $this->reads[] = $column;

        return $this->ruleOf(static fn (SubmittedForm $submitted, self $field): Closure => static function (string $attribute, mixed $own, Closure $fail) use ($submitted, $field, $column, $kind, $refuses, $value, $form): void {
            $other = $submitted->values->get($column->name());
            if (! $refuses($own, $other, $field, $submitted->field($column->name()))) {
                return;
            }
            [$label, $text] = [$submitted->label($column->name()), self::text($value ?? $other)];
            $fail($field->refusal($kind, ['other' => $label, 'date' => $label, 'values' => $text, 'value' => $text], $form));
        });
    }

    /** @param array<string, string|int> $replace */
    protected function refusal(RuleKind $kind, array $replace = [], string $form = ''): string
    {
        $own = $this->messages[$kind->value] ?? null;

        return $own === null ? Catalog::current()->message("validation.{$kind->value}{$form}", $replace) : Catalog::fill($own, $replace);
    }

    /** As Laravel's `prohibited` reads it. */
    protected static function isEmpty(mixed $value): bool
    {
        return $value === null || $value === [] || is_string($value) && trim($value) === '';
    }

    // The browser sends a decimal that the user types as a number, and one that they leave as the text of the model's cast,
    // so the fields tell a number from a text.
    private static function isSame(mixed $own, mixed $other, Field $field, ?Field $beside): bool
    {
        [$isNumber, $besideNumber] = [$field->isNumber(), $beside?->isNumber() ?? false];
        [$a, $b] = $isNumber && $besideNumber ? [self::decimal($own), self::decimal($other)] : [null, null];

        return $a !== null && $b !== null
            ? $a->isEqualTo($b)
            : $isNumber === $besideNumber && Condition::equals($field->comparable($own), $beside === null ? $other : $beside->comparable($other));
    }

    private static function decimal(mixed $value): ?BigDecimal
    {
        // A cast to a string rounds to 14 digits.
        $text = is_float($value) ? json_encode($value) : $value;

        return (is_int($text) || is_string($text)) && preg_match('/^[+-]?[0-9]+(\.[0-9]+)?$/D', (string) $text) === 1 ? BigDecimal::of($text) : null;
    }

    private function addRequiredWhen(Expr $condition): static
    {
        return $this->requiredWhen($this->requiredWhen === null ? $condition : $this->requiredWhen->or($condition));
    }

    private static function text(mixed $value): string
    {
        $value = enum_value($value);

        return match (true) {
            is_string($value) => $value,
            $value === null => '',
            default => (string) json_encode($value),
        };
    }
}
