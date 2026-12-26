<?php

declare(strict_types=1);

namespace Halogen\Export;

use BackedEnum;
use Closure;
use DateTimeInterface;
use Halogen\Action\Input;
use Halogen\Eloquent\Aggregate;
use Halogen\Eloquent\AggregateFunction;
use Halogen\Eloquent\Column as ModelColumn;
use Halogen\Eloquent\RelatedColumn;
use Halogen\Eloquent\Relation;
use Halogen\Table\Computed;
use Illuminate\Database\Eloquent\Model;

/** A column of the file that the list has no column for, or that the file writes otherwise. */
final class ExportColumn
{
    /** @internal */
    public private(set) ?string $label = null;

    /** @internal */
    public private(set) ?Closure $state = null;

    /** @internal */
    public private(set) ?Closure $format = null;

    /** @internal */
    public private(set) string $prefix = '';

    /** @internal */
    public private(set) string $suffix = '';

    /** @internal */
    public private(set) ?int $limit = null;

    /** @internal */
    public private(set) string $separator = ', ';

    /** @internal */
    public private(set) bool $isProtected = true;

    /**
     * @internal
     *
     * @param  ModelColumn<Model, mixed>|RelatedColumn<*, mixed>|Aggregate|Computed  $column
     */
    private function __construct(public readonly ModelColumn|RelatedColumn|Aggregate|Computed $column) {}

    /** @param ModelColumn<Model, mixed> $column */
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
     * Writes what the closure returns for a record, under a name of its own.
     *
     * @template TModel of Model
     * @template TOptions of Input
     *
     * @param  Closure(TModel, TOptions): mixed  $state  It takes the export's options second.
     */
    public static function computed(string $name, Closure $state): self
    {
        $column = new self(new Computed($name, $state));
        $column->state = $state;

        return $column;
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

    /** @param RelatedColumn<*, mixed> $column */
    public static function max(RelatedColumn $column): self
    {
        return new self(new Aggregate(AggregateFunction::Max, $column));
    }

    /** @param RelatedColumn<*, mixed> $column */
    public static function min(RelatedColumn $column): self
    {
        return new self(new Aggregate(AggregateFunction::Min, $column));
    }

    /** @internal As the column of the list that it stands for. */
    public function name(): string
    {
        return $this->column instanceof RelatedColumn ? "{$this->column->relation()}__{$this->column->name()}" : $this->column->name();
    }

    public function label(string $label): self
    {
        $this->label = $label;

        return $this;
    }

    /**
     * Writes what the closure returns for a record in place of the column's value.
     *
     * @template TModel of Model
     * @template TOptions of Input
     *
     * @param  Closure(TModel, TOptions): mixed  $state  It takes the export's options second.
     */
    public function stateUsing(Closure $state): self
    {
        $this->state = $state;

        return $this;
    }

    /**
     * Writes the value as the closure words it, or each of a list's. A record without one writes nothing.
     *
     * @template TValue
     * @template TOptions of Input
     *
     * @param  Closure(TValue, TOptions): string  $format  It takes the export's options second.
     */
    public function formatUsing(Closure $format): self
    {
        $this->format = $format;

        return $this;
    }

    public function prefix(string $prefix): self
    {
        $this->prefix = $prefix;

        return $this;
    }

    public function suffix(string $suffix): self
    {
        $this->suffix = $suffix;

        return $this;
    }

    public function limit(int $characters): self
    {
        $this->limit = $characters;

        return $this;
    }

    /** Between the values of a list, in place of a comma. */
    public function separator(string $separator): self
    {
        $this->separator = $separator;

        return $this;
    }

    /** Writes a text that starts as a formula does as it is. Only for a column whose text nobody but you writes. */
    public function withoutFormulaInjectionProtection(): self
    {
        $this->isProtected = false;

        return $this;
    }
}
