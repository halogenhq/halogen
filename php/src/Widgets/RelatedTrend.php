<?php

declare(strict_types=1);

namespace Halogen\Widgets;

use Halogen\Eloquent\Column;
use Halogen\Eloquent\RelatedColumn;
use Halogen\Schema\Interval;
use Illuminate\Database\Eloquent\Builder;
use Illuminate\Database\Eloquent\Model;
use Illuminate\Database\Eloquent\Relations\BelongsToMany;
use Illuminate\Database\Eloquent\Relations\HasMany;
use Illuminate\Database\Eloquent\Relations\MorphMany;
use Illuminate\Database\Eloquent\Relations\Relation;
use Illuminate\Support\Str;
use LogicException;

/**
 * A figure over time of the records that a relation relates to each record.
 *
 * @internal
 */
final class RelatedTrend
{
    public Interval $interval = Interval::Day;

    public int $last = 30;

    private Figure $figure = Figure::Count;

    /** @var RelatedColumn<*, mixed>|null */
    public private(set) ?RelatedColumn $value = null;

    /** @param RelatedColumn<*, mixed> $date What each related record counts in the bucket of. */
    public function __construct(public readonly RelatedColumn $date) {}

    /** @param RelatedColumn<*, mixed> $value */
    public function of(Figure $figure, RelatedColumn $value): void
    {
        [$this->figure, $this->value] = [$figure, $value];
    }

    public function name(): string
    {
        return Str::snake($this->date->relation())."_trend_{$this->date->name()}";
    }

    /** @return class-string<Model> */
    public function model(): string
    {
        return $this->date->model();
    }

    /** Whether each related record names the record itself, or a join table does. */
    public function isReadable(): bool
    {
        return array_any([HasMany::class, MorphMany::class, BelongsToMany::class], fn (string $kind): bool => is_a((string) $this->date->relationType(), $kind, true));
    }

    /**
     * One query reads the figures of all the records.
     *
     * @param  non-empty-list<Model>  $records
     * @param  callable(Builder<Model>): mixed  $scope
     * @return list<list<int|float>> In the records' order.
     */
    public function read(array $records, callable $scope): array
    {
        $relation = Relation::noConstraints(fn (): mixed => (new ($this->model()))->{$this->date->relation()}());
        [$owner, $key] = match (true) {
            $relation instanceof BelongsToMany => [$relation->getQualifiedForeignPivotKeyName(), $relation->getParentKeyName()],
            $relation instanceof HasMany, $relation instanceof MorphMany => [$relation->getQualifiedForeignKeyName(), $relation->getLocalKeyName()],
            default => throw new LogicException("[{$this->name()}] reads a relation whose records name no record of {$this->model()}."),
        };
        $relation->addEagerConstraints($records);
        /** @var Builder<Model> $query */
        $query = $relation->getQuery();
        $scope($query);
        $related = $relation->getRelated()::class;
        $trend = Trend::of($query, new Column($related, $this->date->name()))->per($this->interval)->last($this->last);
        $figures = $trend->byOwner(new Calculation($this->figure, $this->value === null ? null : new Column($related, $this->value->name())), $owner);

        return array_map(function (Model $record) use ($figures, $key): array {
            $owner = $record->getAttribute($key);

            return (is_int($owner) || is_string($owner) ? $figures[$owner] ?? null : null) ?? array_fill(0, $this->last, 0);
        }, $records);
    }
}
