<?php

declare(strict_types=1);

namespace Halogen\Table;

use Closure;
use Halogen\Schema\FilterIndicator;
use Illuminate\Database\Eloquent\Builder;
use Illuminate\Database\Eloquent\Model;

/** A filter by an object of values, `filter[name][field]=`. */
abstract class FieldsFilter extends Filter
{
    public function accepts(): array
    {
        return [];
    }

    /**
     * What the filter takes of the fields that a query string gives it, or null for nothing.
     *
     * @internal
     *
     * @param  array<mixed>  $asked  Texts, and lists and objects of them, without those that are empty.
     * @return array<mixed>|null
     */
    abstract public function read(array $asked): ?array;

    /**
     * @internal
     *
     * @template TModel of Model
     *
     * @param  Builder<TModel>  $query
     * @param  array<mixed>  $value  What `read()` returned.
     * @param  Closure(Builder<Model>): mixed  $reach  Keeps the related records that the user reaches.
     */
    abstract public function apply(Builder $query, array $value, Closure $reach): void;

    /**
     * @internal
     *
     * @param  array<mixed>  $value  What `read()` returned.
     * @return list<FilterIndicator>|null Null for a filter whose chip shows its label.
     */
    public function indicators(array $value): ?array
    {
        return null;
    }
}
