<?php

declare(strict_types=1);

namespace Halogen\Table;

use BackedEnum;
use Closure;
use DateTimeInterface;
use Halogen\Eloquent\Aggregate;
use Halogen\Eloquent\AggregateFunction;
use Halogen\Eloquent\Column as ModelColumn;
use Halogen\Eloquent\RelatedColumn;
use Halogen\Eloquent\Relation;
use Halogen\Eloquent\ValueKind;
use Halogen\Schema\Absent;
use Halogen\Schema\Alignment;
use Halogen\Schema\CardRole;
use Halogen\Schema\TextColumn as Schema;
use Halogen\Support\FormatsText;
use Illuminate\Database\Eloquent\Model;
use Illuminate\Support\Collection;

use function Illuminate\Support\enum_value;

final class TextColumn extends Column
{
    use FormatsText;

    private bool $wraps = false;

    private ?string $placeholder = null;

    private ?string $tooltip = null;

    private mixed $default = null;

    /**
     * @internal
     *
     * @var ModelColumn<Model, mixed>|null
     */
    public private(set) ?ModelColumn $description = null;

    /** @var list<ModelColumn<Model, mixed>|RelatedColumn<*, mixed>> */
    private array $sortedBy = [];

    /** @var list<ModelColumn<Model, mixed>|RelatedColumn<*, mixed>> */
    private array $searchedBy = [];

    /** @internal */
    public private(set) ?Closure $url = null;

    private bool $opensInNewTab = false;

    /**
     * Shows a boolean as Yes or No. Call `list()` on a column of a list.
     *
     * @param  ModelColumn<Model, string|int|float|bool|BackedEnum|DateTimeInterface|array<mixed>|Collection<array-key, mixed>>  $column
     */
    public static function make(ModelColumn $column): self
    {
        return new self($column);
    }

    /** @param RelatedColumn<*, string|int|float|bool|BackedEnum|DateTimeInterface> $column */
    public static function relationship(RelatedColumn $column): self
    {
        return new self($column);
    }

    /**
     * Shows what the closure returns for a record, under a name of its own.
     *
     * @template TModel of Model
     *
     * @param  Closure(TModel): mixed  $state
     */
    public static function computed(string $name, Closure $state): self
    {
        return new self(new Computed($name, $state));
    }

    /**
     * How many records the relation relates.
     *
     * @param  Relation<*>  $relation
     */
    public static function count(Relation $relation): self
    {
        return new self(new Aggregate(AggregateFunction::Count, $relation));
    }

    /** @param RelatedColumn<*, int|float|numeric-string> $column */
    public static function sum(RelatedColumn $column): self
    {
        return new self(new Aggregate(AggregateFunction::Sum, $column));
    }

    /** @param RelatedColumn<*, int|float|numeric-string> $column */
    public static function avg(RelatedColumn $column): self
    {
        return new self(new Aggregate(AggregateFunction::Avg, $column));
    }

    /**
     * Sorts a computed column by the columns, in turn.
     *
     * @param  ModelColumn<Model, mixed>|RelatedColumn<*, mixed>  ...$columns
     */
    public function sortableBy(ModelColumn|RelatedColumn ...$columns): self
    {
        $this->sortedBy = array_values($columns);
        $this->isSortable = true;

        return $this;
    }

    /**
     * Searches a computed column through the columns.
     *
     * @param  ModelColumn<Model, mixed>|RelatedColumn<*, mixed>  ...$columns
     */
    public function searchableBy(ModelColumn|RelatedColumn ...$columns): self
    {
        $this->searchedBy = array_values($columns);
        $this->isSearchable = true;

        return $this;
    }

    public function sortColumns(): array
    {
        return $this->isSortable && $this->column instanceof Computed ? $this->sortedBy : parent::sortColumns();
    }

    public function searchColumns(): array
    {
        return $this->isSearchable && $this->column instanceof Computed ? $this->searchedBy : parent::searchColumns();
    }

    /** The list's search looks in the column. */
    public function searchable(): self
    {
        $this->isSearchable = true;

        return $this;
    }

    public function wrap(): self
    {
        $this->wraps = true;

        return $this;
    }

    /**
     * Shows another column's value under this one's.
     *
     * @param  ModelColumn<Model, mixed>  $column
     */
    public function description(ModelColumn $column): self
    {
        $this->description = $column;

        return $this;
    }

    /** @internal */
    public function withoutDescription(): self
    {
        $column = clone $this;
        $column->description = null;

        return $column;
    }

    /**
     * Links each cell to the URL, unless it is null or its scheme is none of http, https, mailto and tel.
     *
     * @template TModel of Model
     *
     * @param  Closure(TModel): (string|null)  $url
     */
    public function urlUsing(Closure $url): self
    {
        $this->url = $url;

        return $this;
    }

    public function openUrlInNewTab(): self
    {
        $this->opensInNewTab = true;

        return $this;
    }

    /** What an empty value shows. */
    public function placeholder(string $placeholder): self
    {
        $this->placeholder = $placeholder;

        return $this;
    }

    public function tooltip(string $tooltip): self
    {
        $this->tooltip = $tooltip;

        return $this;
    }

    /** The value that an empty one shows as. */
    public function default(mixed $value): self
    {
        $this->default = enum_value($value);

        return $this;
    }

    public function accepts(): array
    {
        if ($this->column instanceof Aggregate) {
            return [ValueKind::Number];
        }

        return ($this->isList || $this->listLimit !== null) && $this->column instanceof ModelColumn ? [ValueKind::Json] : [ValueKind::Text, ValueKind::Number, ValueKind::Boolean, ValueKind::Date];
    }

    public function problems(): array
    {
        return [
            ...parent::problems(),
            ...$this->formatProblems(),
            ...array_keys(array_filter([
                'has a sortableBy() or a searchableBy(), which only a computed column takes.' => ($this->sortedBy !== [] || $this->searchedBy !== []) && ! $this->column instanceof Computed,
                'has openUrlInNewTab() without a URL: call urlUsing().' => $this->opensInNewTab && $this->url === null,
            ])),
        ];
    }

    public function toSchema(CardRole|Absent $card): Schema
    {
        // Digits line up at the end.
        $this->alignment ??= $this->numeric === null ? null : Alignment::End;

        return new Schema(
            $this->base($card),
            $this->toFormat($this->column, $this->wraps || $this->lineClamp !== null ? true : Absent::Property),
            default: $this->default ?? Absent::Property,
            description: $this->description?->name() ?? Absent::Property,
            openUrlInNewTab: $this->opensInNewTab ?: Absent::Property,
            placeholder: $this->placeholder ?? Absent::Property,
            tooltip: $this->tooltip ?? Absent::Property,
        );
    }
}
