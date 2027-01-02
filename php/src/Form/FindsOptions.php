<?php

declare(strict_types=1);

namespace Halogen\Form;

use Closure;
use Halogen\Eloquent\ModelCast;
use Halogen\Schema\SelectOption;

/**
 * Options that the server finds on each request, from other fields' values or from what the user types.
 *
 * @internal
 */
trait FindsOptions
{
    use FollowsFields {
        find as private ofFields;
    }

    private ?Closure $searchResultsUsing = null;

    private ?Closure $optionLabelsUsing = null;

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
        return $this->searchResultsUsing === null ? $this->ofFields($search, $parents) : $this->optionsOf(self::labels(($this->searchResultsUsing)($search)));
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
     * @param  list<string>  $values
     * @param  list<string>  $parents
     * @return list<SelectOption>
     */
    private function optionsAmong(array $values, array $parents): array
    {
        return $this->optionsUsing === null ? $this->labelled($values) : $this->find('', $parents);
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
}
