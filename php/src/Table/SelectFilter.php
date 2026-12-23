<?php

declare(strict_types=1);

namespace Halogen\Table;

use BackedEnum;
use Halogen\Eloquent\Column as ModelColumn;
use Halogen\Eloquent\Conditions;
use Halogen\Eloquent\RelatedColumn;
use Halogen\Eloquent\ValueKind;
use Halogen\HasLabel;
use Halogen\I18n\Words;
use Halogen\Schema\Absent;
use Halogen\Schema\FilterRelationship;
use Halogen\Schema\Map;
use Halogen\Schema\SelectFilter as Schema;
use Halogen\Support\Name;
use Illuminate\Database\Eloquent\Builder;
use Illuminate\Database\Eloquent\Model;
use Illuminate\Database\Eloquent\Relations\BelongsTo;

final class SelectFilter extends Filter
{
    // The value of the choice that keeps the records without one.
    private const string EMPTY = '__empty';

    private const int MAX_VALUES = 1000;

    /** @var array<string>|null */
    private ?array $options = null;

    /** @var list<string> */
    private array $defaults = [];

    private bool $isEnum = false;

    private bool $isMultiple = false;

    private bool $isSearchable = false;

    private bool $isPreloaded = false;

    private bool $hasEmptyOption = false;

    private ?string $emptyOptionLabel = null;

    private ?string $placeholder = null;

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
        $enum = (new ($column->model()))->getCasts()[$column->name()] ?? null;
        if (is_string($enum) && is_a($enum, BackedEnum::class, true)) {
            $filter->options = [];
            foreach ($enum::cases() as $case) {
                $filter->options[$case->value] = $case instanceof HasLabel ? $case->label() : Words::text((new Name($case->name))->label());
            }
        }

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

    /** @param array<string> $options The labels, by the value that the column holds. */
    public function options(array $options): self
    {
        $this->options = $options;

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
            searchable: $this->isSearchable ?: Absent::Property,
        );
    }

    /** @internal Whether the list reads the first related records with the page. */
    public function loadsOptions(): bool
    {
        return $this->column instanceof RelatedColumn && (! $this->isSearchable || $this->isPreloaded);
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

    public function read(string|array $asked): string|array|null
    {
        if (is_string($asked)) {
            return $asked === self::EMPTY && $this->hasEmptyOption || $this->offers($asked) ? $asked : null;
        }
        $values = array_slice(array_values(array_unique(array_filter($asked, $this->offers(...)))), 0, self::MAX_VALUES);

        return $values === [] ? null : $values;
    }

    public function initial(): string|array|null
    {
        return count($this->defaults) > 1 ? $this->defaults : $this->defaults[0] ?? null;
    }

    public function apply(Builder $query, string|array $value): void
    {
        $column = $query->qualifyColumn($this->column instanceof RelatedColumn ? $this->column->belongsTo()->getForeignKeyName() : $this->column->name());
        match (true) {
            is_array($value) => $query->whereIn($column, $value),
            $value === self::EMPTY && $this->hasEmptyOption => $query->whereNull($column),
            default => $query->where($column, $value),
        };
    }

    public function problems(): array
    {
        $isRelationship = $this->column instanceof RelatedColumn;
        $unknown = array_filter($this->defaults, fn (string $value): bool => $this->read($value) === null);

        return array_keys(array_filter([
            'needs a column that the model casts to a backed enum' => $this->isEnum && $this->options === null,
            'has no options' => ! $isRelationship && ! $this->isEnum && ($this->options ?? []) === [],
            'takes no options() beside its relationship' => $isRelationship && $this->options !== null,
            'has several default() values without multiple()' => count($this->defaults) > 1 && ! $this->isMultiple,
            'offers no '.implode(' or ', $unknown).' for its default()' => $unknown !== [] && ($isRelationship || $this->options !== null),
            "can't have an emptyOption() with multiple()" => $this->hasEmptyOption && $this->isMultiple,
            'has preload() without a relationship to load' => $this->isPreloaded && ! $isRelationship,
        ]));
    }

    private function offers(string $value): bool
    {
        if ($this->column instanceof RelatedColumn) {
            $relation = $this->column->belongsTo();

            return Conditions::takesKey($relation->getRelated(), $relation->getOwnerKeyName(), $value);
        }

        return array_key_exists($value, $this->options ?? []);
    }
}
