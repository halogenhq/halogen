<?php

declare(strict_types=1);

namespace Halogen\Table;

use BackedEnum;
use Closure;
use Halogen\Eloquent\Column as ModelColumn;
use Halogen\Eloquent\Conditions;
use Halogen\Eloquent\RelatedColumn;
use Halogen\Eloquent\TableColumns;
use Halogen\Eloquent\ValueKind;
use Halogen\Form\OfferedRecords;
use Halogen\Form\OptionSettings;
use Halogen\Schema\Absent;
use Halogen\Schema\FilterRelationship;
use Halogen\Schema\Map;
use Halogen\Schema\SelectFilter as Schema;
use Halogen\Schema\SelectOption;
use Halogen\Support\EnumLabels;
use Illuminate\Contracts\Auth\Authenticatable;
use Illuminate\Database\Eloquent\Builder;
use Illuminate\Database\Eloquent\Model;
use Illuminate\Database\Eloquent\Relations\BelongsTo;

final class SelectFilter extends ValueFilter
{
    // The value of the choice that keeps the records without one.
    private const string EMPTY = '__empty';

    private const int MAX_VALUES = 1000;

    /** @var array<string>|null */
    private ?array $options = null;

    /** @var Closure(Authenticatable): array<string>|null */
    private ?Closure $optionsUsing = null;

    /** @var list<string> */
    private array $defaults = [];

    private bool $isEnum = false;

    private bool $isMultiple = false;

    private bool $isSearchable = false;

    private bool $isPreloaded = false;

    private bool $hasEmptyOption = false;

    private ?string $emptyOptionLabel = null;

    private ?string $placeholder = null;

    private ?Closure $query = null;

    private ?Closure $optionLabel = null;

    /** @var Closure(string): array<string>|null */
    private ?Closure $searchResults = null;

    /** @var Closure(list<string>): array<string>|null */
    private ?Closure $optionLabels = null;

    /**
     * Give it its `options()`.
     *
     * @param  ModelColumn<Model, string|int|BackedEnum>  $column
     */
    public static function make(ModelColumn $column): self
    {
        return new self($column);
    }

    /**
     * Offers the cases of the enum that the model casts the column to.
     *
     * @param  ModelColumn<Model, BackedEnum>  $column
     */
    public static function enum(ModelColumn $column): self
    {
        $filter = new self($column);
        $filter->isEnum = true;
        $filter->options = EnumLabels::ofColumn($column);

        return $filter;
    }

    /**
     * Offers the related records that the user reaches in their own resource, by the title.
     *
     * @param  RelatedColumn<BelongsTo<covariant Model, covariant Model>, string>  $title
     */
    public static function relationship(RelatedColumn $title): self
    {
        return new self($title);
    }

    /** Keeps the records of a query of the host's own for the chosen options. Give it `queryUsing()`. */
    public static function query(string $name): self
    {
        return new self(null, $name);
    }

    /**
     * Keeps the records that match the conditions which the closure adds for the chosen values. It gets no value that the
     * filter doesn't offer, and one alone without `multiple()`. A relationship's filter keeps what it does, and the closure
     * narrows the related records that it offers.
     *
     * @template TModel of Model
     *
     * @param  Closure(Builder<TModel>, non-empty-list<string>): mixed  $query
     */
    public function queryUsing(Closure $query): self
    {
        $this->query = $query;

        return $this;
    }

    /**
     * Finds the options as the user types, by value. The text is empty until they do.
     *
     * @param  Closure(string): array<string>  $search
     */
    public function searchResultsUsing(Closure $search): self
    {
        $this->searchResults = $search;

        return $this;
    }

    /**
     * Labels the chosen values of `searchResultsUsing()`, by value. The filter offers no value that it leaves out.
     *
     * @param  Closure(list<string>): array<string>  $labels
     */
    public function optionLabelsUsing(Closure $labels): self
    {
        $this->optionLabels = $labels;

        return $this;
    }

    /**
     * Labels each related record in place of its title.
     *
     * @template TModel of Model
     *
     * @param  Closure(TModel): string  $label
     */
    public function optionLabelUsing(Closure $label): self
    {
        $this->optionLabel = $label;

        return $this;
    }

    /** @param array<string> $options The labels, by the value that the column holds. */
    public function options(array $options): self
    {
        $this->options = $options;

        return $this;
    }

    /**
     * Loads the options for the user, after the records of each visit. Any value of the column filters the list, whether or
     * not it's among them.
     *
     * @template TUser of Authenticatable
     *
     * @param  Closure(TUser): array<string>  $options  The labels, by the value that the column holds.
     */
    public function optionsUsing(Closure $options): self
    {
        /** @var Closure(Authenticatable): array<string> $options */
        $this->optionsUsing = $options;

        return $this;
    }

    public function multiple(): self
    {
        $this->isMultiple = true;

        return $this;
    }

    /** The user types to narrow the options, which for a relationship load as they type. */
    public function searchable(): self
    {
        $this->isSearchable = true;

        return $this;
    }

    /** Loads a searchable relationship's first options with the list. */
    public function preload(): self
    {
        $this->isPreloaded = true;

        return $this;
    }

    /** Offers the records without a value. */
    public function emptyOption(): self
    {
        $this->hasEmptyOption = true;

        return $this;
    }

    public function emptyOptionLabel(string $label): self
    {
        $this->emptyOptionLabel = $label;

        return $this;
    }

    /** The text of the filter while it keeps every record. */
    public function placeholder(string $placeholder): self
    {
        $this->placeholder = $placeholder;

        return $this;
    }

    public function default(string|int|BackedEnum ...$values): self
    {
        $this->defaults = array_map(
            fn (string|int|BackedEnum $value): string => (string) ($value instanceof BackedEnum ? $value->value : $value),
            array_values($values),
        );

        return $this;
    }

    public function accepts(): array
    {
        return $this->column instanceof RelatedColumn || $this->isEnum ? [ValueKind::Text] : [ValueKind::Text, ValueKind::Number];
    }

    /** @internal */
    public function toSchema(): Schema
    {
        return new Schema(
            $this->base(),
            default: $this->initial() ?? Absent::Property,
            emptyOption: $this->hasEmptyOption ?: Absent::Property,
            emptyOptionLabel: $this->emptyOptionLabel ?? Absent::Property,
            multiple: $this->isMultiple ?: Absent::Property,
            options: $this->options === null ? Absent::Property : new Map($this->options),
            placeholder: $this->placeholder ?? Absent::Property,
            preload: $this->isPreloaded ?: Absent::Property,
            relationship: $this->column instanceof RelatedColumn ? new FilterRelationship($this->column->relation(), $this->column->name()) : Absent::Property,
            searchResults: $this->searchResults === null ? Absent::Property : true,
            searchable: $this->isSearchable ?: Absent::Property,
        );
    }

    /** @internal Whether the server finds the options as the user types. */
    public function findsOptions(): bool
    {
        return $this->searchResults !== null;
    }

    /**
     * What `searchResultsUsing()` finds, or null for a filter that has its options.
     *
     * @internal
     *
     * @return list<SelectOption>|null
     */
    public function found(string $search): ?array
    {
        return $this->searchResults === null ? null : self::selectable(($this->searchResults)($search));
    }

    /**
     * @internal
     *
     * @param  list<string>  $values
     * @return list<SelectOption>
     */
    public function labelled(array $values): array
    {
        $labels = $values === [] || $this->optionLabels === null ? [] : ($this->optionLabels)($values);

        return self::selectable(array_intersect_key($labels, array_flip($values)));
    }

    /**
     * @param  array<string>  $labels
     * @return list<SelectOption>
     */
    private static function selectable(array $labels): array
    {
        return array_map(fn (string $label, int|string $value): SelectOption => new SelectOption($label, (string) $value), array_values($labels), array_keys($labels));
    }

    /** @internal The related records that the filter offers, or null for one without a relationship. */
    public function offeredRecords(): ?OfferedRecords
    {
        if (! $this->column instanceof RelatedColumn) {
            return null;
        }
        $settings = new OptionSettings;
        $settings->label = $this->optionLabel;
        $narrow = $this->query;
        $settings->query = $narrow === null ? null : function (Builder $query) use ($narrow): Builder {
            $narrow($query);

            return $query;
        };

        return OfferedRecords::of($this->column, $settings);
    }

    /** @internal Whether the list loads the options with its records. */
    public function loadsOptions(): bool
    {
        return $this->optionsUsing !== null || $this->column instanceof RelatedColumn && (! $this->isSearchable || $this->isPreloaded);
    }

    /** @internal The filter with the options of the user. A guest has none. */
    public function withOptionsOf(?Authenticatable $user): self
    {
        return $this->optionsUsing === null ? $this : $this->withLoaded($user === null ? [] : ($this->optionsUsing)($user), false);
    }

    /**
     * @internal
     *
     * @param  array<string>  $options
     */
    public function withLoaded(array $options, bool $hasMore): self
    {
        $filter = clone $this;
        $filter->options = $options;
        $filter->isSearchable = $this->isSearchable || $hasMore;

        return $filter;
    }

    /** @internal */
    public function read(string|array $asked): string|array|null
    {
        if ($this->searchResults !== null) {
            $values = array_slice(array_values(array_unique((array) $asked)), 0, $this->isMultiple ? self::MAX_VALUES : 1);
            $offered = array_column($this->labelled($values), 'value');
            $values = array_values(array_filter($values, fn (string $value): bool => in_array($value, $offered, true)));

            return is_string($asked) ? $values[0] ?? null : ($values === [] ? null : $values);
        }
        if (is_string($asked)) {
            return $asked === self::EMPTY && $this->hasEmptyOption || $this->offers($asked) ? $asked : null;
        }
        $values = array_slice(array_values(array_unique(array_filter($asked, $this->offers(...)))), 0, self::MAX_VALUES);

        return $values === [] ? null : $values;
    }

    /** @internal */
    public function initial(): string|array|null
    {
        return count($this->defaults) > 1 ? $this->defaults : $this->defaults[0] ?? null;
    }

    /** @internal */
    public function apply(Builder $query, string|array $value): void
    {
        if ($this->column === null) {
            $query->where(fn (Builder $query) => $this->query === null ? null : ($this->query)($query, array_slice((array) $value, 0, $this->isMultiple ? null : 1)));

            return;
        }
        $column = $query->qualifyColumn($this->column instanceof RelatedColumn ? $this->column->belongsTo()->getForeignKeyName() : $this->column->name());
        match (true) {
            is_array($value) => $query->whereIn($column, $value),
            $value === self::EMPTY && $this->hasEmptyOption => $query->whereNull($column),
            default => $query->where($column, $value),
        };
        $offered = $value === self::EMPTY && $this->hasEmptyOption ? null : $this->offeredRecords();
        if ($offered?->settings->query !== null) {
            $records = Conditions::narrowed($offered->model::query(), $offered->settings->query);
            $query->whereIn($column, $records->select($records->qualifyColumn($offered->key)));
        }
    }

    /** @internal */
    public function problems(): array
    {
        $isRelationship = $this->column instanceof RelatedColumn;
        $isOfQuery = $this->column === null;
        $isFound = $this->searchResults !== null;
        $unknown = $isFound ? [] : array_filter($this->defaults, fn (string $value): bool => $this->read($value) === null);

        return array_keys(array_filter([
            'needs a column that the model casts to a backed enum' => $this->isEnum && $this->options === null,
            'has no options' => ! $isRelationship && ! $isFound && ! $this->isEnum && $this->optionsUsing === null && ($this->options ?? []) === [],
            'takes no options() beside its relationship' => $isRelationship && $this->options !== null,
            'takes optionsUsing() on a column alone, without options(), enum() or searchResultsUsing()' => $this->optionsUsing !== null && (! $this->column instanceof ModelColumn || $this->options !== null || $isFound),
            'has several default() values without multiple()' => count($this->defaults) > 1 && ! $this->isMultiple,
            'offers no '.implode(' or ', $unknown).' for its default()' => $unknown !== [] && ($isRelationship || $this->options !== null),
            "can't have an emptyOption() with multiple()" => $this->hasEmptyOption && $this->isMultiple,
            'has no query to keep: call queryUsing()' => $isOfQuery && $this->query === null,
            'keeps a column, so its queryUsing() never runs. Make it with query()' => ! $isOfQuery && ! $isRelationship && $this->query !== null,
            'has no related records for its optionLabelUsing()' => ! $isRelationship && $this->optionLabel !== null,
            'finds its options with searchResultsUsing(), which only a filter made with query() takes' => ! $isOfQuery && $isFound,
            'takes no options() beside searchResultsUsing()' => $isFound && $this->options !== null,
            'needs both searchResultsUsing() and optionLabelsUsing()' => $isFound !== ($this->optionLabels !== null),
            "can't have an emptyOption(), which keeps the records whose column holds nothing" => $isOfQuery && $this->hasEmptyOption,
            'has preload() without a relationship to load' => $this->isPreloaded && ! $isRelationship,
        ]));
    }

    private function offers(string $value): bool
    {
        if ($this->column instanceof RelatedColumn) {
            $relation = $this->column->belongsTo();

            return Conditions::takesKey($relation->getRelated(), $relation->getOwnerKeyName(), $value);
        }

        if ($this->optionsUsing !== null && $this->column instanceof ModelColumn) {
            $cases = EnumLabels::ofColumn($this->column);

            // PostgreSQL refuses to compare a number with text.
            return $cases !== null ? isset($cases[$value]) : TableColumns::isText($this->column->holder(), $this->column->name()) || preg_match('/^-?\d{1,18}$/', $value) === 1;
        }

        return array_key_exists($value, $this->options ?? []);
    }
}
