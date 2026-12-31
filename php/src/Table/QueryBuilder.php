<?php

declare(strict_types=1);

namespace Halogen\Table;

use Closure;
use Halogen\Schema\QueryBuilder as Schema;
use Halogen\Schema\QueryBuilderProps;
use Halogen\Schema\QueryConstraint;
use Halogen\Schema\QueryOperator;
use Illuminate\Database\Eloquent\Builder;
use Illuminate\Database\Eloquent\Model;
use Illuminate\Support\Str;

/**
 * A filter by a tree of rules, each of which applies one of the constraints. An "or" block keeps the records that any of its
 * groups of rules does. A tree with a rule that the builder doesn't take filters nothing.
 */
final class QueryBuilder extends FieldsFilter
{
    public const int MAX_RULES = 100;

    public const int MAX_DEPTH = 5;

    private const string INVERSE = '.inverse';

    /** @var list<Constraint> */
    private array $constraints = [];

    private int $maxRules = self::MAX_RULES;

    private int $maxDepth = self::MAX_DEPTH;

    public static function make(string $name = 'builder'): self
    {
        return new self(null, $name);
    }

    /** @param list<Constraint> $constraints What a rule may compare. */
    public function constraints(array $constraints): self
    {
        $this->constraints = $constraints;

        return $this;
    }

    /** At most a hundred. */
    public function maxRules(int $rules): self
    {
        $this->maxRules = $rules;

        return $this;
    }

    /** How deep the rules nest, at most five levels. One offers no "or" block. */
    public function maxDepth(int $depth): self
    {
        $this->maxDepth = $depth;

        return $this;
    }

    /** @internal */
    public function toSchema(): Schema
    {
        return new Schema($this->base(), new QueryBuilderProps(array_map(fn (Constraint $constraint): QueryConstraint => $constraint->toSchema(), $this->constraints), $this->maxDepth, $this->maxRules));
    }

    /**
     * @internal
     *
     * @param  Closure(Constraint): bool  $isOpen
     */
    public function only(Closure $isOpen): self
    {
        $filter = clone $this;
        $filter->constraints = array_values(array_filter($this->constraints, $isOpen));

        return $filter;
    }

    /**
     * @internal
     *
     * @return list<Constraint>
     */
    public function offered(): array
    {
        return $this->constraints;
    }

    /** @internal */
    public function read(array $asked): ?array
    {
        $rules = 0;

        return $asked === [] || $this->group($asked, 1, $rules) === null ? null : $asked;
    }

    /** @internal */
    public function apply(Builder $query, array $value, Closure $reach): void
    {
        $rules = 0;
        $keep = $this->group($value, 1, $rules);
        if ($keep !== null) {
            $query->where(fn (Builder $query): mixed => $keep($query, $reach));
        }
    }

    /** @internal */
    public function problems(): array
    {
        $names = array_map(fn (Constraint $constraint): string => $constraint->name(), $this->constraints);

        return [
            ...array_keys(array_filter([
                'has no constraints()' => $this->constraints === [],
                'has two constraints of one column' => count(array_unique($names)) < count($names),
                'takes from one to '.self::MAX_RULES." rules, not {$this->maxRules}" => $this->maxRules < 1 || $this->maxRules > self::MAX_RULES,
                'nests from one to '.self::MAX_DEPTH." levels, not {$this->maxDepth}" => $this->maxDepth < 1 || $this->maxDepth > self::MAX_DEPTH,
            ])),
            ...array_merge([], ...array_map(fn (Constraint $constraint): array => array_map(fn (string $problem): string => "[{$constraint->name()}] {$problem}", $constraint->problems()), $this->constraints)),
        ];
    }

    /**
     * Those that every rule of the group keeps, or null for one that the builder doesn't take.
     *
     * @param  array<mixed>  $asked
     * @return (Closure(Builder<covariant Model>, Closure(Builder<Model>): mixed): mixed)|null
     */
    private function group(array $asked, int $depth, int &$rules): ?Closure
    {
        $parts = [];
        foreach ($depth > $this->maxDepth ? [null] : $asked as $at => $rule) {
            $part = is_int($at) && is_array($rule) ? $this->part($rule, $depth, $rules) : null;
            if ($part === null) {
                return null;
            }
            $parts[$at] = $part;
        }
        ksort($parts);

        return function (Builder $query, Closure $reach) use ($parts): void {
            foreach ($parts as $part) {
                $query->where(fn (Builder $query): mixed => $part($query, $reach));
            }
        };
    }

    /**
     * @param  array<mixed>  $rule
     * @return (Closure(Builder<covariant Model>, Closure(Builder<Model>): mixed): mixed)|null
     */
    private function part(array $rule, int $depth, int &$rules): ?Closure
    {
        if (array_key_exists('or', $rule)) {
            return count($rule) === 1 && is_array($rule['or']) ? $this->any($rule['or'], $depth, $rules) : null;
        }
        $rules++;
        $operator = $rule['operator'] ?? null;
        $constraint = array_find($this->constraints, fn (Constraint $one): bool => $one->name() === ($rule['constraint'] ?? null));
        if ($rules > $this->maxRules || $constraint === null || ! is_string($operator) || array_diff_key($rule, ['constraint' => true, 'operator' => true, 'value' => true]) !== []) {
            return null;
        }
        $isInverse = str_ends_with($operator, self::INVERSE);
        $operator = Str::chopEnd($operator, self::INVERSE);
        $condition = $constraint->condition($operator, $rule['value'] ?? null);
        if ($condition === null || ! $isInverse) {
            return $condition;
        }
        // A record without a value isn't the value either, but it's neither below nor above a bound.
        $keepsNull = in_array(QueryOperator::from($operator), [QueryOperator::Contains, QueryOperator::StartsWith, QueryOperator::EndsWith, QueryOperator::Equals, QueryOperator::Is], true);

        return fn (Builder $query, Closure $reach): mixed => $query
            ->whereNot(fn (Builder $query): mixed => $condition($query, $reach))
            ->when($keepsNull, fn (Builder $query): mixed => $query->orWhereNull($query->qualifyColumn($constraint->name())));
    }

    /**
     * @param  array<mixed>  $asked
     * @return (Closure(Builder<covariant Model>, Closure(Builder<Model>): mixed): mixed)|null
     */
    private function any(array $asked, int $depth, int &$rules): ?Closure
    {
        $groups = [];
        foreach ($asked as $at => $group) {
            $group = is_int($at) && is_array($group) ? $this->group($group, $depth + 1, $rules) : null;
            if ($group === null) {
                return null;
            }
            $groups[] = $group;
        }

        return function (Builder $query, Closure $reach) use ($groups): void {
            foreach ($groups as $group) {
                $query->orWhere(fn (Builder $query): mixed => $group($query, $reach));
            }
        };
    }
}
