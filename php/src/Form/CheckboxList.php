<?php

declare(strict_types=1);

namespace Halogen\Form;

use BackedEnum;
use Closure;
use Halogen\Action\Input;
use Halogen\Eloquent\Column;
use Halogen\Eloquent\RelatedColumn;
use Halogen\Eloquent\ValueKind;
use Halogen\Schema\Absent;
use Halogen\Schema\CheckboxList as Schema;
use Halogen\Schema\Relationship;
use Illuminate\Database\Eloquent\Model;
use Illuminate\Database\Eloquent\Relations\BelongsToMany;
use Illuminate\Support\Collection;

/** Checks several options, which a list of the model holds, or several related records. */
final class CheckboxList extends Field implements ChoosesRecords
{
    use TakesColumns, TakesOptionGroups, TakesOptions, TakesSeveral {
        TakesOptions::rules as private optionRules;
        TakesOptions::dehydrate as private dehydrateOptions;
    }

    /** @var array<string> */
    private array $descriptions = [];

    private bool $isBulkToggleable = false;

    private bool $isSearchable = false;

    /**
     * Give it its `options()`.
     *
     * @param  Column<Model|Input, array<array-key, mixed>|Collection<covariant array-key, covariant mixed>>  $column
     */
    public static function make(Column $column): self
    {
        return new self($column);
    }

    /**
     * Offers the cases of the enum that the model casts the list to, as `AsEnumCollection::of(Channel::class)` does.
     *
     * @param  Column<Model|Input, array<array-key, BackedEnum>|Collection<covariant array-key, covariant BackedEnum>>  $column
     */
    public static function enum(Column $column): self
    {
        return self::ofEnum($column);
    }

    /**
     * Checks related records, whose rows of the join table a write adds and removes. It offers those that the user lists
     * in their own resource, by the title.
     *
     * @param  RelatedColumn<BelongsToMany<covariant Model, covariant Model, *, *>, string>  $title
     */
    public static function belongsToMany(RelatedColumn $title): self
    {
        return new self($title);
    }

    /** What the create page starts with. */
    public function default(string|int|BackedEnum ...$values): static
    {
        return $this->setDefaults($values);
    }

    /** @param array<string> $descriptions By the option's value. */
    public function descriptions(array $descriptions): static
    {
        $this->descriptions = array_replace($this->descriptions, $descriptions);

        return $this;
    }

    /** Checks or clears every option at once. */
    public function bulkToggleable(): static
    {
        $this->isBulkToggleable = true;

        return $this;
    }

    public function searchable(): static
    {
        $this->isSearchable = true;

        return $this;
    }

    /** The column, or the relation's name. */
    public function name(): string
    {
        return $this->column instanceof RelatedColumn ? $this->column->relation() : parent::name();
    }

    public function accepts(): array
    {
        return [$this->column instanceof RelatedColumn ? ValueKind::Text : ValueKind::Json];
    }

    public function relatedRecords(?string $type = null): ?OfferedRecords
    {
        return $this->column instanceof RelatedColumn ? OfferedRecords::of($this->column) : null;
    }

    public function link(): ?Link
    {
        return $this->column instanceof RelatedColumn ? new Link($this->column->relation()) : null;
    }

    public function rules(): array
    {
        return $this->column instanceof RelatedColumn ? $this->listRules() : $this->optionRules();
    }

    public function dehydrate(mixed $value): mixed
    {
        return $this->column instanceof RelatedColumn && is_array($value)
            ? array_values(array_unique(array_map(self::text(...), $value)))
            : $this->dehydrateOptions($value);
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
            relationship: $this->column instanceof RelatedColumn ? new Relationship($this->column->name()) : Absent::Property,
            searchable: $this->isSearchable ?: Absent::Property,
        );
    }

    public function problems(): array
    {
        if ($this->column instanceof RelatedColumn) {
            $isFixed = $this->options !== null || $this->optionGroups !== [] || $this->descriptions !== [] || $this->disabledOptions !== [] || $this->disabledOptionsUsing !== null;

            return $isFixed ? ["offers its relationship's records: drop `options()`, `optionGroups()`, `descriptions()` and what disables one."] : [];
        }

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
