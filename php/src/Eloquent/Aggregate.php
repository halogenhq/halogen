<?php

declare(strict_types=1);

namespace Halogen\Eloquent;

use Illuminate\Database\Eloquent\Builder;
use Illuminate\Database\Eloquent\Model;
use Illuminate\Database\Eloquent\Relations\Relation as EloquentRelation;
use Illuminate\Support\Str;

/**
 * What the database computes of the records that a relation relates to each record.
 *
 * @internal
 */
final readonly class Aggregate
{
    /** @param Relation<*>|RelatedColumn<*, mixed> $of */
    public function __construct(public AggregateFunction $function, private Relation|RelatedColumn $of) {}

    /** The attribute that Laravel gives it, such as `comments_count`. */
    public function name(): string
    {
        return implode('_', array_filter([Str::snake($this->relation()), $this->function->value, $this->column()?->name()]));
    }

    /** @return class-string<Model> */
    public function model(): string
    {
        return $this->of->model();
    }

    public function relation(): string
    {
        return $this->of instanceof RelatedColumn ? $this->of->relation() : $this->of->name();
    }

    /** @return class-string<EloquentRelation<*, *, *>>|null */
    public function relationType(): ?string
    {
        return $this->of->relationType();
    }

    /** @return RelatedColumn<*, mixed>|null */
    public function column(): ?RelatedColumn
    {
        return $this->of instanceof RelatedColumn ? $this->of : null;
    }

    /**
     * @template TModel of Model
     *
     * @param  Builder<TModel>  $query
     * @param  callable(Builder<Model>): mixed  $scope
     */
    public function select(Builder $query, callable $scope): void
    {
        $relation = ["{$this->relation()} as {$this->name()}" => $scope];
        match ($this->function) {
            AggregateFunction::Count => $query->withCount($relation),
            AggregateFunction::Exists => $query->withExists($relation),
            AggregateFunction::Sum => $query->withSum($relation, (string) $this->column()?->name()),
            AggregateFunction::Avg => $query->withAvg($relation, (string) $this->column()?->name()),
            AggregateFunction::Max => $query->withMax($relation, (string) $this->column()?->name()),
            AggregateFunction::Min => $query->withMin($relation, (string) $this->column()?->name()),
        };
    }

    /**
     * What it computes over the related records, which a query of them selects. Of no value, a sum is zero as in `read()`.
     *
     * @param  Builder<*>  $related
     */
    public function over(Builder $related): Sql
    {
        $column = $this->column();
        $value = $column === null ? '*' : $related->getQuery()->getGrammar()->wrap($related->qualifyColumn($column->name()));

        return new Sql($this->function === AggregateFunction::Sum ? "coalesce(sum({$value}), 0)" : "{$this->function->value}({$value})");
    }

    /** Whether a record may have none, as of an average of no records. */
    public function isNullable(): bool
    {
        return in_array($this->function, [AggregateFunction::Avg, AggregateFunction::Max, AggregateFunction::Min], true);
    }

    public function isText(): bool
    {
        $column = $this->picked();

        return $column !== null && TableColumns::isText($column->holder(), $column->name());
    }

    /**
     * The related column whose own value it is, as of a maximum. Null for one that the database works out.
     *
     * @return RelatedColumn<*, mixed>|null
     */
    public function picked(): ?RelatedColumn
    {
        return in_array($this->function, [AggregateFunction::Max, AggregateFunction::Min], true) ? $this->column() : null;
    }

    /** Of no record, a sum is zero and any other nothing. */
    public function read(Model $record): mixed
    {
        $value = $record->getAttribute($this->name());
        $value = is_numeric($value) ? $value : ($this->function === AggregateFunction::Sum ? 0 : null);

        return match ($this->function) {
            AggregateFunction::Max, AggregateFunction::Min => $record->getAttribute($this->name()),
            AggregateFunction::Count => (int) $value,
            AggregateFunction::Exists => (bool) $record->getAttribute($this->name()),
            AggregateFunction::Avg => $value === null ? null : (float) $value,
            // A decimal goes over the wire as the text that its cast gives.
            AggregateFunction::Sum => is_string($value) && str_contains($value, '.') && $this->isDecimal() ? $value : $value + 0,
        };
    }

    private function isDecimal(): bool
    {
        $column = $this->column();

        return $column !== null && str_starts_with((string) ModelCast::of($column->holder(), $column->name()), 'decimal');
    }
}
