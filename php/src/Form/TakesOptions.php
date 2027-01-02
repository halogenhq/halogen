<?php

declare(strict_types=1);

namespace Halogen\Form;

use BackedEnum;
use Closure;
use Halogen\Action\Input;
use Halogen\Eloquent\Column;
use Halogen\Eloquent\ModelCast;
use Halogen\Eloquent\ValueKind;
use Halogen\Schema\Absent;
use Halogen\Schema\Color;
use Halogen\Schema\CustomColor;
use Halogen\Schema\CustomIcon;
use Halogen\Schema\Icon;
use Halogen\Schema\Map;
use Halogen\Schema\SelectOption;
use Halogen\Support\EnumLabels;
use Halogen\Support\EnumLooks;
use Halogen\Support\Name;
use Illuminate\Contracts\Support\Arrayable;
use Illuminate\Database\Eloquent\Model;
use Illuminate\Translation\PotentiallyTranslatedString;
use Illuminate\Validation\Rule;
use Stringable;

use function Illuminate\Support\enum_value;

/** @internal */
trait TakesOptions
{
    use NeedsValue;

    /** @var array<string>|null */
    private ?array $options = null;

    private bool $isEnum = false;

    private bool $isBoolean = false;

    /** @var list<string> */
    private array $disabledOptions = [];

    /** @var (Closure(string): bool)|null */
    private ?Closure $disabledOptionsUsing = null;

    private int $defaultCount = 0;

    /** @param array<string> $options The labels, by the value that the column holds. */
    public function options(array $options): static
    {
        $this->options = array_replace($this->options ?? [], $options);

        return $this;
    }

    /** Shows the options without offering them. A write refuses them too. */
    public function disabledOptions(string|int|BackedEnum ...$values): static
    {
        $this->disabledOptions = [...$this->disabledOptions, ...array_map(self::text(...), array_values($values))];

        return $this;
    }

    /**
     * Decides on each request which options the user can't choose.
     *
     * @param  Closure(string): bool  $disabled
     */
    public function disabledOptionsUsing(Closure $disabled): static
    {
        $this->disabledOptionsUsing = $disabled;

        return $this;
    }

    public function accepts(): array
    {
        return match (true) {
            $this->isMultiple() => [ValueKind::Json],
            $this->isBoolean => [ValueKind::Boolean],
            default => [ValueKind::Text, ValueKind::Number],
        };
    }

    /**
     * @internal
     *
     * @return list<string|Closure>
     */
    public function validationRules(): array
    {
        return [...($this->isMultiple() ? [] : $this->presence()), ...$this->countRules(), ...($this->isBoolean ? ['boolean:strict'] : []), ...$this->caseRules()];
    }

    /** @internal */
    public function defaults(): array
    {
        return parent::defaults() + ($this->isMultiple() ? [$this->name() => []] : []);
    }

    /**
     * @internal
     *
     * @return list<never>|null
     */
    public function blank(): ?array
    {
        return $this->isMultiple() ? [] : null;
    }

    /** @internal */
    public function hydrate(mixed $value, Model $record): mixed
    {
        return $this->isMultiple() && is_array($value) ? array_map(self::text(...), array_values($value)) : $value;
    }

    /**
     * A list keeps each value as its option declares it, so that the numbers of a list stay numbers. Options found on a
     * request have texts.
     *
     * @internal
     */
    public function dehydrate(mixed $value): mixed
    {
        if (! is_array($value)) {
            return $value;
        }
        if ($this->findsOptions()) {
            return array_values(array_unique(array_map(self::text(...), $value)));
        }
        $declared = array_combine($this->values(), $this->values());

        return array_map(fn (mixed $one): string|int => $declared[self::text($one)] ?? self::text($one), array_values($value));
    }

    public function problems(): array
    {
        return $this->optionProblems();
    }

    protected function needsChoice(): bool
    {
        return ! $this->isNullable && ! $this->isMultiple() && ! in_array('', $this->values(), true);
    }

    protected function isMultiple(): bool
    {
        return false;
    }

    protected function takesTexts(): bool
    {
        return $this->isMultiple();
    }

    protected function hasDefault(): bool
    {
        return $this->isMultiple() || parent::hasDefault();
    }

    protected function toDefault(mixed $value): mixed
    {
        if ($this->isMultiple()) {
            $values = $value instanceof Arrayable ? $value->toArray() : $value;

            return array_map(self::text(...), is_array($values) ? array_values($values) : [$values]);
        }

        $one = is_array($value) ? $value[0] ?? null : $value;

        return is_bool($one) ? $one : self::text($one);
    }

    /** @param Column<Model|Input, mixed> $column */
    private static function ofEnum(Column $column): self
    {
        $field = new self($column);
        $field->isEnum = true;
        $enum = ModelCast::enum($field->cast());
        if ($enum !== null) {
            $field->options = EnumLabels::of($enum::cases());
        }

        return $field;
    }

    /** @param Column<Model|Input, bool> $column */
    private static function ofBoolean(Column $column): self
    {
        $field = new self($column);
        $field->isBoolean = true;

        return $field;
    }

    /** @return array<Icon|CustomIcon> */
    private function enumIcons(): array
    {
        return EnumLooks::icons($this->cases());
    }

    /** @return array<Color|CustomColor> */
    private function enumColors(): array
    {
        return EnumLooks::colors($this->cases());
    }

    /** @return array<BackedEnum> */
    private function cases(): array
    {
        $enum = $this->isEnum ? ModelCast::enum($this->cast()) : null;

        return $enum === null ? [] : $enum::cases();
    }

    /** @return list<string|int> Each value once, in the order that the field shows them. */
    private function values(): array
    {
        return $this->isBoolean ? ['true', 'false'] : array_keys($this->offers());
    }

    /** @return array<string> The labels of every option, in a group or out of one. */
    private function offers(): array
    {
        return $this->options ?? [];
    }

    /** @return list<string> */
    private function disabledValues(): array
    {
        $isDisabled = fn (string $value): bool => in_array($value, $this->disabledOptions, true)
            || $this->disabledOptionsUsing !== null && ($this->disabledOptionsUsing)($value);

        return array_values(array_filter(array_map(strval(...), $this->values()), $isDisabled));
    }

    /** @return list<string|Closure> */
    private function countRules(): array
    {
        return [];
    }

    /** @return list<string> What the model's enum can hold, whatever the field offers. */
    private function caseRules(): array
    {
        $enum = $this->isMultiple() ? null : ModelCast::enum($this->cast());

        return $enum === null ? [] : [(string) Rule::in(array_column($enum::cases(), 'value'))];
    }

    /** Whether the options are records, which have a rule of their own. */
    private function offersRecords(): bool
    {
        return false;
    }

    /**
     * @param  list<array<string, mixed>>  $kept  The stored values that the form may keep, whether the option of one is disabled or gone.
     * @return Closure(string, mixed, Closure(string): PotentiallyTranslatedString): void
     */
    private function offered(array $kept): Closure
    {
        return function (string $attribute, mixed $value, Closure $fail) use ($kept): void {
            /** @var Closure(string): PotentiallyTranslatedString $fail */
            $held = array_merge(...array_map(fn (array $values): array => $this->chosen($values[$this->name()] ?? null), $kept));
            $allowed = array_flip([...array_diff(array_map(strval(...), $this->values()), $this->disabledValues()), ...$held]);
            foreach ($this->isMultiple() && is_array($value) ? $value : [$value] as $one) {
                $text = is_bool($one) && $this->isBoolean ? var_export($one, true) : $one;
                if (! is_string($text) && ! is_int($text) || ! isset($allowed[$text])) {
                    $fail('validation.in')->translate();

                    return;
                }
            }
        };
    }

    /** @return list<string> What a stored value chooses. */
    private function chosen(mixed $value): array
    {
        return array_values(array_filter(
            array_map(fn (mixed $one): string => is_bool($one) ? var_export($one, true) : self::text($one), is_array($value) ? $value : [$value]),
            fn (string $one): bool => $one !== '',
        ));
    }

    /** @return list<SelectOption>|Absent */
    private function shownOptions(): array|Absent
    {
        return $this->options === null || $this->options === [] ? Absent::Property : $this->optionsOf($this->options);
    }

    /**
     * @param  array<string>  $options
     * @return list<SelectOption>
     */
    private function optionsOf(array $options): array
    {
        return array_map(fn (string $label, int|string $value): SelectOption => $this->option($label, (string) $value), array_values($options), array_keys($options));
    }

    private function option(string $label, string $value): SelectOption
    {
        return new SelectOption($label, $value);
    }

    /** @return list<string>|Absent */
    private function shownDisabled(): array|Absent
    {
        return $this->disabledValues() ?: Absent::Property;
    }

    /**
     * @template T
     *
     * @param  array<T>  $entries
     * @return Map<T>|Absent
     */
    private static function mapOf(array $entries): Map|Absent
    {
        return $entries === [] ? Absent::Property : new Map($entries);
    }

    /**
     * @param  array<string, array<mixed>>  $keyed  What the field gives its options by their values, by the setter's name.
     * @return list<string>
     */
    private function optionProblems(array $keyed = []): array
    {
        if ($this->findsOptions()) {
            return $this->requestProblems($keyed);
        }
        $values = array_map(strval(...), $this->values());
        $fixed = $this->fixedDefault();
        $defaults = array_map(fn (mixed $value): string => is_bool($value) ? var_export($value, true) : self::text($value), is_array($fixed) ? $fixed : ($fixed === null ? [] : [$fixed]));
        $enum = ModelCast::enum($this->cast());
        $wrong = match (true) {
            $this->isBoolean => [],
            $enum !== null => array_diff($values, array_map(fn (BackedEnum $case): string => (string) $case->value, $enum::cases())),
            ! $this->isMultiple() && $this->kind() === ValueKind::Number => array_filter($values, fn (string $value): bool => ! is_numeric($value)),
            default => [],
        };

        $problems = array_keys(array_filter([
            'needs a column that the model casts to a backed enum.' => $this->isEnum && $enum === null,
            'offers nothing: call `options()`.' => ! $this->isEnum && $this->options === null && $values === [],
            'chooses yes or no: drop `options()`.' => $this->isBoolean && $this->options !== null,
            "needs a list from the model: cast it to 'array'." => $this->isMultiple() && ! ModelCast::isJson($this->cast()),
            'offers '.self::quoted($wrong).", which the model's cast can't hold." => $wrong !== [],
            'starts with several values and holds one.' => $this->defaultCount > 1 && ! $this->isMultiple(),
            'starts with '.self::quoted(array_diff($defaults, $values)).', which it doesn\'t offer.' => array_diff($defaults, $values) !== [] && $values !== [],
            'disables '.self::quoted(array_diff($this->disabledOptions, $values)).', which it doesn\'t offer.' => array_diff($this->disabledOptions, $values) !== [],
        ]));
        foreach ($keyed as $setter => $entries) {
            $unknown = array_diff(array_map(strval(...), array_keys($entries)), $values);
            if ($unknown !== []) {
                $problems[] = "has `{$setter}()` for ".self::quoted($unknown).", which it doesn't offer.";
            }
        }

        return $problems;
    }

    /** @param array<string> $values */
    private static function quoted(array $values): string
    {
        return '['.implode('], [', $values).']';
    }

    /** @param array<mixed> $values */
    private function setDefaults(array $values): static
    {
        $this->defaultCount = count($values);

        return $this->setDefault($values === [] ? null : array_values($values));
    }

    private static function text(mixed $value): string
    {
        $value = enum_value($value);

        return is_scalar($value) || $value instanceof Stringable ? (string) $value : '';
    }
}
