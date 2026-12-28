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
 * Options that the server finds on each request, from other fields' values or from what the user types.
 *
 * @internal
 */
trait FindsOptions
{
    private ?Closure $optionsUsing = null;

    /** @var list<Column<Model|Input, mixed>|FieldValue> */
    private array $parents = [];

    private ?Closure $searchResultsUsing = null;

    private ?Closure $optionLabelsUsing = null;

    /**
     * Finds the options from the values of other fields of the form, as text and in their order. While one of them is
     * empty, the select offers nothing. A write takes only an option of the values that it submits. The select of an item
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
     * Finds the options that match what the user types, which is an empty text as the select opens. It needs
     * `optionLabelsUsing()` too.
     *
     * @param  Closure(string): array<string>  $results  The labels, by the value that the column holds.
     */
    public function searchResultsUsing(Closure $results): static
    {
        $this->searchResultsUsing = $results;

        return $this;
    }

    /**
     * Labels the values that the select holds, where `searchResultsUsing()` finds its options. A write takes only a value
     * that it labels.
     *
     * @param  Closure(list<string>): array<string>  $labels  The labels, by the value.
     */
    public function optionLabelsUsing(Closure $labels): static
    {
        $this->optionLabelsUsing = $labels;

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

        return match (true) {
            $this->optionsUsing === null => $this->searchResultsUsing === null ? [] : $this->optionsOf(self::labels(($this->searchResultsUsing)($search))),
            in_array('', $parents, true) => [],
            default => $this->optionsOf(self::labels(($this->optionsUsing)(...$parents))),
        };
    }

    /**
     * @internal
     *
     * @param  list<string>  $values
     * @return list<SelectOption>
     */
    public function labelled(array $values): array
    {
        $labels = $values === [] || $this->optionLabelsUsing === null ? [] : self::labels(($this->optionLabelsUsing)($values));
        $chosen = [];
        foreach ($values as $value) {
            if (isset($labels[$value])) {
                $chosen[$value] = $labels[$value];
            }
        }

        return $this->optionsOf($chosen);
    }

    /** @internal */
    public function findsOptions(): bool
    {
        return $this->optionsUsing !== null || $this->searchResultsUsing !== null || $this->optionLabelsUsing !== null;
    }

    /** @internal */
    public function searches(): bool
    {
        return $this->searchResultsUsing !== null;
    }

    /**
     * @internal
     *
     * @return list<string>
     */
    public function parentsOfOptions(): array
    {
        return array_map(fn (Column|FieldValue $parent): string => $parent->name(), $this->parents);
    }

    /** @internal */
    public static function parentText(mixed $value): string
    {
        return is_bool($value) ? var_export($value, true) : self::text($value);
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
            $options = $values === null ? [] : ($this->optionsUsing === null ? $this->labelled($values) : $this->find('', $parents));
            if ($values === null || array_diff($values, array_map(fn (SelectOption $option): string => $option->value, $options)) !== []) {
                $fail('validation.in')->translate();
            }
        };
    }

    /** @return list<string> */
    private function finderProblems(): array
    {
        return array_keys(array_filter([
            'finds its options with `optionsUsing()` or with `searchResultsUsing()`: keep one.' => $this->optionsUsing !== null && $this->searchResultsUsing !== null,
            'finds its options as the user types and labels none of them: add `optionLabelsUsing()`, which names the values that it holds and checks those of a write.' => $this->searchResultsUsing !== null && $this->optionLabelsUsing === null,
            'has `optionLabelsUsing()` and nothing that finds options: add `searchResultsUsing()`.' => $this->optionLabelsUsing !== null && $this->searchResultsUsing === null,
            'finds its options on each request: drop `options()`, `optionGroups()` and what disables one.' => $this->options !== null || $this->optionGroups !== []
                || $this->disabledOptions !== [] || $this->disabledOptionsUsing !== null,
            "needs a list from the model: cast it to 'array'." => $this->isMultiple() && ! ModelCast::isJson($this->cast()),
        ]));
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
            throw new LogicException("A select's options are their labels by value.");
        }

        /** @var array<string> $labels */
        return $labels;
    }
}
