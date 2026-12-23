<?php

declare(strict_types=1);

namespace Halogen\Table;

use Closure;
use Halogen\Eloquent\Column as ModelColumn;
use Halogen\Eloquent\Relation;
use Halogen\I18n\Words;
use Halogen\Schema\Absent;
use Halogen\Schema\QueryConstraint;
use Halogen\Schema\QueryConstraintKind;
use Halogen\Schema\QueryOperator;
use Halogen\Schema\SelectOption;
use Illuminate\Database\Eloquent\Builder;
use Illuminate\Database\Eloquent\Model;

/** What a rule of a query builder may compare. */
abstract class Constraint
{
    private string $label;

    /** @var list<QueryOperator>|null */
    private ?array $operators = null;

    /** @internal */
    protected bool $isNullable = false;

    /** @param ModelColumn<Model, mixed>|Relation<*> $column */
    final protected function __construct(
        /** @internal */
        public readonly ModelColumn|Relation $column,
    ) {
        $this->label = Words::column($column->name());
    }

    /** @internal */
    abstract protected function kind(): QueryConstraintKind;

    /**
     * @internal
     *
     * @return non-empty-list<QueryOperator>
     */
    abstract protected function known(): array;

    /**
     * What the operator keeps for a value, or null for a value that isn't one of the constraint's.
     *
     * @internal
     *
     * @param  list<string>  $values
     * @return (Closure(Builder<covariant Model>, Closure(Builder<Model>): mixed): mixed)|null
     */
    abstract protected function comparison(QueryOperator $operator, array $values): ?Closure;

    public function label(string $label): static
    {
        $this->label = $label;

        return $this;
    }

    /** Offers these operators alone, in this order. */
    public function operators(QueryOperator ...$operators): static
    {
        $this->operators = array_values($operators);

        return $this;
    }

    /** @internal */
    public function name(): string
    {
        return $this->column->name();
    }

    /**
     * @internal
     *
     * @return (Closure(Builder<covariant Model>, Closure(Builder<Model>): mixed): mixed)|null
     */
    public function condition(string $operator, mixed $value): ?Closure
    {
        $operator = QueryOperator::tryFrom($operator);
        if ($operator === null || ! in_array($operator, $this->offered(), true)) {
            return null;
        }
        if ($operator === QueryOperator::IsFilled && $this->column instanceof ModelColumn) {
            $name = $this->name();

            return fn (Builder $query): mixed => $query->whereNotNull($query->qualifyColumn($name));
        }
        $values = array_values(array_filter((array) $value, is_string(...)));

        return is_array($value) && (count($values) !== count($value) || ! array_is_list($value)) ? null : $this->comparison($operator, $values);
    }

    /** @internal */
    public function toSchema(): QueryConstraint
    {
        return new QueryConstraint($this->kind(), $this->label, $this->name(), $this->offered(), options: $this->choices() ?? Absent::Property);
    }

    /**
     * @internal
     *
     * @return list<string>
     */
    public function problems(): array
    {
        $unknown = array_filter($this->operators ?? [], fn (QueryOperator $operator): bool => ! in_array($operator, $this->all(), true));

        return $unknown === [] ? [] : ['has no operator '.implode(' or ', array_map(fn (QueryOperator $operator): string => $operator->value, $unknown))];
    }

    /**
     * @internal
     *
     * @return list<SelectOption>|null
     */
    protected function choices(): ?array
    {
        return null;
    }

    /** @return list<QueryOperator> */
    private function offered(): array
    {
        return $this->operators ?? $this->all();
    }

    /** @return list<QueryOperator> */
    private function all(): array
    {
        return $this->isNullable ? [...$this->known(), QueryOperator::IsFilled] : $this->known();
    }
}
