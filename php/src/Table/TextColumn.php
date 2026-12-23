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
use Illuminate\Database\Eloquent\Relations\BelongsTo;
use Illuminate\Database\Eloquent\Relations\HasOne;
use Illuminate\Support\Collection;

use function Illuminate\Support\enum_value;

final class TextColumn extends Column
{
    use DescribesCells, FormatsText, NamesColumns;

    private bool $wraps = false;

    /** @internal */
    public private(set) bool $isTranslatable = false;

    private ?string $placeholder = null;

    private mixed $default = null;

    /** @internal */
    public private(set) ?Closure $url = null;

    /** @internal */
    public private(set) bool $linksToRelated = false;

    private bool $opensInNewTab = false;

    /**
     * Shows a boolean as Yes or No. Call `list()` or `bulleted()` on a column of a list.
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

    public function wrap(): self
    {
        $this->wraps = true;

        return $this;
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
        $this->linksToRelated = false;

        return $this;
    }

    /** Links each cell to its related record's page in the panel, where the user may open it. */
    public function urlToRelated(): self
    {
        $this->url = null;
        $this->linksToRelated = true;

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

    /** The value that an empty one shows as. */
    public function default(mixed $value): self
    {
        $this->default = enum_value($value);

        return $this;
    }

    /** Shows, sorts and searches a translated column in the language that the list's switcher picks. */
    public function translatable(): self
    {
        $this->isTranslatable = true;

        return $this;
    }

    public function accepts(): array
    {
        if ($this->isTranslatable) {
            return [ValueKind::Json];
        }
        if ($this->column instanceof Aggregate) {
            return [ValueKind::Number];
        }

        return ($this->isList || $this->isBulleted || $this->listLimit !== null) && $this->column instanceof ModelColumn ? [ValueKind::Json]
            : ($this->showsMoment() ? [ValueKind::Date] : [ValueKind::Text, ValueKind::Number, ValueKind::Boolean, ValueKind::Date]);
    }

    public function problems(): array
    {
        return [
            ...parent::problems(),
            ...$this->formatProblems(),
            ...array_keys(array_filter([
                'is translatable(), which only a column of the record itself is.' => $this->isTranslatable && ! $this->column instanceof ModelColumn,
                'has openUrlInNewTab() without a URL: call urlUsing().' => $this->opensInNewTab && $this->url === null && ! $this->linksToRelated,
                'has urlToRelated(), which only a column of a relation to one record takes.' => $this->linksToRelated && ! ($this->column instanceof RelatedColumn && array_any([BelongsTo::class, HasOne::class], fn (string $kind): bool => is_a($this->column->relationType() ?? '', $kind, true))),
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
