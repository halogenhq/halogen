<?php

declare(strict_types=1);

namespace Halogen\Form;

use BackedEnum;
use Closure;
use Halogen\Action\Input;
use Halogen\Eloquent\Column;
use Halogen\Eloquent\ModelCast;
use Halogen\Eloquent\RelatedColumn;
use Halogen\Eloquent\ValueKind;
use Halogen\RelatedValues\OffersOptions;
use Halogen\RelatedValues\RelatedValue;
use Halogen\Schema\Absent;
use Halogen\Schema\CheckboxList as Schema;
use Halogen\Schema\Relationship;
use Illuminate\Database\Eloquent\Model;
use Illuminate\Database\Eloquent\Relations\BelongsToMany;
use Illuminate\Support\Collection;

/** Checks several options, which a list of the model holds, or several related records. */
final class CheckboxList extends Field implements ChoosesRecords
{
    use FollowsFields, TakesCards, TakesColumns, TakesOptionGroups, TakesOptions, TakesSeveral {
        TakesOptions::validationRules as private optionRules;
        TakesOptions::dehydrate as private dehydrateOptions;
    }

    /** @var array<string> */
    private array $descriptions = [];

    private bool $isBulkToggleable = false;

    private bool $isSearchable = false;

    private ?int $optionsLimit = null;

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

    /**
     * Checks options that a class of your own offers for each record, and keeps in a table of its own. `input()` names the
     * value, since no column of the record holds it.
     *
     * @template TModel of Model
     *
     * @param  Column<TModel, mixed>  $column
     * @param  RelatedValue<TModel, *>&OffersOptions<TModel>  $value
     */
    public static function related(Column $column, RelatedValue&OffersOptions $value): self
    {
        return (new self($column))->keptBy($value);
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

    /** Checks or clears every option at once, and those of each group. */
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

    /** How many related records the list shows, the first by title, which are 50 unless set. */
    public function optionsLimit(int $limit): static
    {
        $this->optionsLimit = $limit;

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
        return $this->column instanceof RelatedColumn ? OfferedRecords::of($this->column, $this->optionsLimit === null ? new OptionSettings : new OptionSettings($this->optionsLimit)) : null;
    }

    public function link(): ?Link
    {
        return $this->column instanceof RelatedColumn ? new Link($this->column->relation(), $this->maxItemsForProcessing) : null;
    }

    /** @internal */
    public function validationRules(): array
    {
        return $this->offersRecords() ? $this->listRules() : $this->optionRules();
    }

    /** @internal */
    public function dehydrate(mixed $value): mixed
    {
        return $this->offersRecords() && is_array($value)
            ? array_values(array_unique(array_map(self::text(...), $value)))
            : $this->dehydrateOptions($value);
    }

    /** @internal */
    public function toSchema(): Schema
    {
        return new Schema(
            $this->base(),
            bulkToggleable: $this->isBulkToggleable ?: Absent::Property,
            cards: $this->isCards ?: Absent::Property,
            columns: $this->columns,
            descriptions: self::mapOf($this->descriptions),
            disabledOptions: $this->shownDisabled(),
            gridDirection: $this->gridDirection,
            icons: self::mapOf($this->cardIcons()),
            maxItems: $this->maxItems ?? Absent::Property,
            minItems: $this->minItems ?? Absent::Property,
            optionGroups: $this->shownGroups(),
            options: $this->shownOptions(),
            optionsFrom: $this->parentNames(),
            recordOptions: $this->related !== null ?: Absent::Property,
            relationship: $this->column instanceof RelatedColumn ? new Relationship($this->column->name()) : Absent::Property,
            searchable: $this->isSearchable ?: Absent::Property,
        );
    }

    /** @internal */
    public function problems(): array
    {
        $limit = array_keys(array_filter([
            'shows no related record, which `optionsLimit()` counts: start it with `CheckboxList::belongsToMany()`.' => $this->optionsLimit !== null && ! $this->column instanceof RelatedColumn,
            'loads no options: give `optionsLimit()` one at least.' => $this->optionsLimit !== null && $this->optionsLimit < 1,
        ]));
        if ($this->offersRecords()) {
            $isFixed = $this->options !== null || $this->optionGroups !== [] || $this->descriptions !== [] || $this->icons !== [] || $this->disabledOptions !== [] || $this->disabledOptionsUsing !== null || $this->findsOptions();

            $offers = $this->related === null ? 'its relationship\'s records' : 'what its related value does';

            return [...$limit, ...array_keys(array_filter([
                "offers {$offers}: drop `options()`, `optionGroups()`, `descriptions()`, `icons()` and what disables one or finds others." => $isFixed,
                "keeps a list: cast its related value to 'array'." => $this->related !== null && ! ModelCast::isJson($this->cast()),
            ]))];
        }

        return [...$limit, ...$this->optionProblems(['descriptions' => $this->descriptions, 'icons' => $this->icons])];
    }

    /** Whether the options come from the server for each reader, rather than from the field. */
    private function offersRecords(): bool
    {
        return $this->column instanceof RelatedColumn || $this->related !== null;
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
