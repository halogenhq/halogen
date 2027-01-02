<?php

declare(strict_types=1);

namespace Halogen\Form;

use Closure;
use Halogen\Action\Input;
use Halogen\Eloquent\Column;
use Halogen\Eloquent\ModelCast;
use Halogen\Schema\Absent;
use Halogen\Schema\SelectOption;
use Illuminate\Database\Eloquent\Model;
use Illuminate\Translation\PotentiallyTranslatedString;
use LogicException;

/**
 * Options that the server finds on each request from the values of other fields.
 *
 * @internal
 */
trait FollowsFields
{
    private ?Closure $optionsUsing = null;

    /** @var list<Column<Model|Input, mixed>|FieldValue> */
    private array $parents = [];

    /**
     * Finds the options from the values of other fields of the form, as text and in their order. While one of them is
     * empty, the field offers nothing. A write takes only an option of the values that it submits. The field of an item
     * takes `outerField()` too, for a field of the form around it.
     *
     * @param  (Closure(string): array<string>)|(Closure(string, string): array<string>)|(Closure(string, string, string): array<string>)  $options  The labels, by the value that the column holds.
     * @param  Column<Model|Input, mixed>|FieldValue  $parent
     * @param  Column<Model|Input, mixed>|FieldValue  ...$others
     */
    public function optionsUsing(Closure $options, Column|FieldValue $parent, Column|FieldValue ...$others): static
    {
        $this->optionsUsing = $options;
        $this->parents = array_values([$parent, ...$others]);

        return $this;
    }

    /**
     * @internal
     *
     * @param  list<string>  $parents
     * @return list<SelectOption>
     */
    public function find(string $search, array $parents): array
    {
        $parents = array_pad(array_slice($parents, 0, count($this->parents)), count($this->parents), '');

        return $this->optionsUsing === null || in_array('', $parents, true) ? [] : $this->optionsOf(self::labels(($this->optionsUsing)(...$parents)));
    }

    /** @internal */
    public function findsOptions(): bool
    {
        return $this->optionsUsing !== null;
    }

    /** @internal */
    public function parentsOfOptions(): array
    {
        return array_map(fn (Column|FieldValue $parent): string => $parent->name(), $this->parents);
    }

    /** @internal */
    public function dependsOn(): array
    {
        return $this->parentsOfOptions();
    }

    /** @internal */
    public function choiceRules(SubmittedForm $form): array
    {
        return match (true) {
            $this->findsOptions() => [$this->found($form)],
            $this->offersRecords() => [],
            default => [$this->offered($form->kept)],
        };
    }

    /** @return string|list<string>|Absent */
    private function parentNames(): string|array|Absent
    {
        $names = $this->parentsOfOptions();

        return match (count($names)) {
            0 => Absent::Property,
            1 => $names[0],
            default => $names,
        };
    }

    /**
     * @return Closure(string, mixed, Closure(string): PotentiallyTranslatedString): void
     */
    private function found(SubmittedForm $form): Closure
    {
        return function (string $attribute, mixed $value, Closure $fail) use ($form): void {
            /** @var Closure(string): PotentiallyTranslatedString $fail */
            $values = is_array($value) === $this->isMultiple() ? self::texts($value) : null;
            $parentsOf = fn (Closure $read): array => array_map(fn (string $name): string => self::parentText($read($name)), $this->parentsOfOptions());
            $parents = $parentsOf($form->current(...));
            // The options may have changed since the record took its value.
            if ($values !== null && array_any($form->kept, fn (array $held): bool => $parents === $parentsOf(fn (string $name): mixed => $held[$name] ?? null) && $values === self::texts($held[$this->name()] ?? null))) {
                return;
            }
            $options = $values === null ? [] : $this->optionsAmong($values, $parents);
            if ($values === null || array_diff($values, array_map(fn (SelectOption $option): string => $option->value, $options)) !== []) {
                $fail('validation.in')->translate();
            }
        };
    }

    /**
     * @param  list<string>  $values
     * @param  list<string>  $parents
     * @return list<SelectOption> The options that the values may be, as the request finds them.
     */
    private function optionsAmong(array $values, array $parents): array
    {
        return $this->find('', $parents);
    }

    /**
     * @param  array<string, array<mixed>>  $keyed  What the field gives its options by their values, by the setter's name.
     * @return list<string>
     */
    private function requestProblems(array $keyed): array
    {
        $given = array_keys(array_filter($keyed));

        return array_keys(array_filter([
            'finds its options on each request: drop the setters that fix or disable one.' => $this->options !== null || $this->values() !== []
                || $this->disabledOptions !== [] || $this->disabledOptionsUsing !== null,
            'finds its options on each request, and `'.implode('()`, `', $given).'()` names fixed ones: drop it.' => $given !== [],
            "needs a list from the model: cast it to 'array'." => $this->isMultiple() && ! ModelCast::isJson($this->cast()),
        ]));
    }

    private static function parentText(mixed $value): string
    {
        return is_bool($value) ? var_export($value, true) : self::text($value);
    }

    /** @return list<string>|null Null where the browser sent what is no choice. */
    private static function texts(mixed $value): ?array
    {
        $values = is_array($value) ? array_values($value) : [$value];

        return array_all($values, fn (mixed $one): bool => is_string($one) || is_int($one) || is_float($one)) ? array_map(self::text(...), $values) : null;
    }

    /** @return array<string> */
    private static function labels(mixed $labels): array
    {
        if (! is_array($labels) || ! array_all($labels, fn (mixed $label): bool => is_string($label))) {
            throw new LogicException("A field's options are their labels by value.");
        }

        /** @var array<string> $labels */
        return $labels;
    }
}
