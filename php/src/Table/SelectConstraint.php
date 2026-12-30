<?php

declare(strict_types=1);

namespace Halogen\Table;

use BackedEnum;
use Closure;
use Halogen\Eloquent\Column as ModelColumn;
use Halogen\Schema\QueryConstraintKind;
use Halogen\Schema\QueryOperator;
use Halogen\Schema\SelectOption;
use Halogen\Support\EnumLabels;
use Illuminate\Database\Eloquent\Builder;
use Illuminate\Database\Eloquent\Model;

/** Keeps the records whose column holds one of the chosen options. */
final class SelectConstraint extends Constraint
{
    /** @var array<string> */
    private array $options = [];

    private bool $isOfEnum = false;

    /** @param ModelColumn<Model, string|int|BackedEnum> $column */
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
        $constraint = new self($column);
        $constraint->isOfEnum = true;
        $constraint->options = EnumLabels::ofColumn($column) ?? [];

        return $constraint;
    }

    /** @param array<string> $options The labels, by the value that the column holds. */
    public function options(array $options): self
    {
        $this->options = $options;

        return $this;
    }

    /** Offers the records with a value, and those without one. */
    public function nullable(): self
    {
        $this->isNullable = true;

        return $this;
    }

    /** @internal */
    public function problems(): array
    {
        return [...parent::problems(), ...($this->options !== [] ? [] : [$this->isOfEnum ? 'needs a column that the model casts to a backed enum' : 'has no options()'])];
    }

    /** @internal */
    protected function kind(): QueryConstraintKind
    {
        return QueryConstraintKind::Select;
    }

    /** @internal */
    protected function known(): array
    {
        return [QueryOperator::Is];
    }

    /** @internal */
    protected function choices(): array
    {
        return array_map(fn (string $label, int|string $value): SelectOption => new SelectOption($label, (string) $value), array_values($this->options), array_keys($this->options));
    }

    /** @internal */
    protected function comparison(QueryOperator $operator, array $values): ?Closure
    {
        $name = $this->name();

        return $values === [] || array_any($values, fn (string $value): bool => ! array_key_exists($value, $this->options)) ? null
            : fn (Builder $query): mixed => $query->whereIn($query->qualifyColumn($name), $values);
    }
}
