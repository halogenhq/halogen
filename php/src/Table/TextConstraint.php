<?php

declare(strict_types=1);

namespace Halogen\Table;

use Closure;
use Halogen\Eloquent\Column as ModelColumn;
use Halogen\Eloquent\Dialect;
use Halogen\Schema\QueryConstraintKind;
use Halogen\Schema\QueryOperator;
use Illuminate\Database\Eloquent\Builder;
use Illuminate\Database\Eloquent\Model;

/** Compares a text, whatever its case and its accents. */
final class TextConstraint extends Constraint
{
    private const int MAX_LENGTH = 1000;

    /** @param ModelColumn<Model, string> $column */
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
        return QueryConstraintKind::Text;
    }

    /** @internal */
    protected function known(): array
    {
        return [QueryOperator::Contains, QueryOperator::StartsWith, QueryOperator::EndsWith, QueryOperator::Equals];
    }

    /** @internal */
    protected function comparison(QueryOperator $operator, array $values): ?Closure
    {
        if (count($values) !== 1 || mb_strlen($values[0]) > self::MAX_LENGTH) {
            return null;
        }
        $name = $this->name();

        return function (Builder $query) use ($name, $values, $operator): void {
            Dialect::whereLike(
                $query,
                $name,
                $values[0],
                startsWith: in_array($operator, [QueryOperator::StartsWith, QueryOperator::Equals], true),
                endsWith: in_array($operator, [QueryOperator::EndsWith, QueryOperator::Equals], true),
            );
        };
    }
}
