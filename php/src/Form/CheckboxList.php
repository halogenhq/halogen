<?php

declare(strict_types=1);

namespace Halogen\Form;

use BackedEnum;
use Closure;
use Halogen\Eloquent\Column;
use Halogen\Schema\Absent;
use Halogen\Schema\CheckboxList as Schema;
use Illuminate\Database\Eloquent\Model;
use Illuminate\Support\Collection;

/** Checks several options, which a list of the model holds. */
final class CheckboxList extends Field
{
    use TakesColumns, TakesOptionGroups, TakesOptions, TakesSeveral;

    /** @var array<string> */
    private array $descriptions = [];

    private bool $isBulkToggleable = false;

    private bool $isSearchable = false;

    /**
     * Give it its `options()`.
     *
     * @param  Column<Model, array<array-key, mixed>|Collection<covariant array-key, covariant mixed>>  $column
     */
    public static function make(Column $column): self
    {
        return new self($column);
    }

    /**
     * Offers the cases of the enum that the model casts the list to, as `AsEnumCollection::of(Channel::class)` does.
     *
     * @param  Column<Model, array<array-key, BackedEnum>|Collection<covariant array-key, covariant BackedEnum>>  $column
     */
    public static function enum(Column $column): self
    {
        return self::ofEnum($column);
    }

    /** What the create page starts with. */
    public function default(string|int|BackedEnum ...$values): self
    {
        return $this->setDefaults($values);
    }

    /** @param array<string> $descriptions By the option's value. */
    public function descriptions(array $descriptions): self
    {
        $this->descriptions = array_replace($this->descriptions, $descriptions);

        return $this;
    }

    /** Checks or clears every option at once. */
    public function bulkToggleable(): self
    {
        $this->isBulkToggleable = true;

        return $this;
    }

    public function searchable(): self
    {
        $this->isSearchable = true;

        return $this;
    }

    public function toSchema(): Schema
    {
        return new Schema(
            $this->base(),
            bulkToggleable: $this->isBulkToggleable ?: Absent::Property,
            columns: $this->columns,
            descriptions: self::mapOf($this->descriptions),
            disabledOptions: $this->shownDisabled(),
            gridDirection: $this->gridDirection,
            maxItems: $this->maxItems ?? Absent::Property,
            minItems: $this->minItems ?? Absent::Property,
            optionGroups: $this->shownGroups(),
            options: $this->shownOptions(),
            searchable: $this->isSearchable ?: Absent::Property,
        );
    }

    public function problems(): array
    {
        return $this->optionProblems(['descriptions' => $this->descriptions]);
    }

    protected function isMultiple(): bool
    {
        return true;
    }

    /** @return array<string> */
    private function offers(): array
    {
        return $this->grouped();
    }

    /** @return list<string|Closure> */
    private function countRules(): array
    {
        return $this->listRules();
    }
}
