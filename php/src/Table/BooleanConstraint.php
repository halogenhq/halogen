<?php

declare(strict_types=1);

namespace Halogen\Table;

use Closure;
use Halogen\Eloquent\Column as ModelColumn;
use Halogen\Schema\QueryConstraintKind;
use Halogen\Schema\QueryOperator;
use Illuminate\Database\Eloquent\Builder;
use Illuminate\Database\Eloquent\Model;

/** Keeps the records whose column is true, or false. */
final class BooleanConstraint extends Constraint
{
    /** @param ModelColumn<Model, bool> $column */
    public static function make(ModelColumn $column): self
    {
        return new self($column);
    }

    /** Offers the records with a value, and those without one. */
    public function nullable(): self
    {
        $this->isNullable = true;

        return $this;
    }

    /** @internal */
    protected function kind(): QueryConstraintKind
    {
        return QueryConstraintKind::Boolean;
    }

    /** @internal */
    protected function known(): array
    {
        return [QueryOperator::IsTrue];
    }

    /** @internal */
    protected function comparison(QueryOperator $operator, array $values): Closure
    {
        $name = $this->name();

        return fn (Builder $query): mixed => $query->where($query->qualifyColumn($name), true);
    }
}
