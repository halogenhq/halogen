<?php

declare(strict_types=1);

namespace Halogen\Table;

use Closure;
use Halogen\Eloquent\Relation;
use Halogen\Eloquent\Trash;
use Halogen\Schema\QueryConstraintKind;
use Halogen\Schema\QueryOperator;
use Illuminate\Database\Eloquent\Builder;

/** Keeps the records that the relation relates one to that the user reaches, or none. */
final class RelationshipConstraint extends Constraint
{
    /** @param Relation<*> $relation */
    public static function make(Relation $relation): self
    {
        return new self($relation);
    }

    /** @internal */
    protected function kind(): QueryConstraintKind
    {
        return QueryConstraintKind::Relationship;
    }

    /** @internal */
    protected function known(): array
    {
        return [QueryOperator::IsFilled];
    }

    /** @internal */
    protected function comparison(QueryOperator $operator, array $values): Closure
    {
        $name = $this->name();

        return fn (Builder $query, Closure $reach): mixed => $query->whereHas(Trash::relation($query, $name), fn (Builder $related): mixed => $reach($related));
    }
}
