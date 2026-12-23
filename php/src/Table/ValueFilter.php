<?php

declare(strict_types=1);

namespace Halogen\Table;

use Illuminate\Database\Eloquent\Builder;
use Illuminate\Database\Eloquent\Model;

/** A filter by a value, or by several. */
abstract class ValueFilter extends Filter
{
    /**
     * What the filter takes of the values that a query string gives it, or null for nothing.
     *
     * @internal
     *
     * @param  string|list<string>  $asked
     * @return string|list<string>|null
     */
    abstract public function read(string|array $asked): string|array|null;

    /**
     * What the list keeps while its query string sets no filter.
     *
     * @internal
     *
     * @return string|list<string>|null
     */
    abstract public function initial(): string|array|null;

    /**
     * @internal
     *
     * @template TModel of Model
     *
     * @param  Builder<TModel>  $query
     * @param  string|list<string>  $value  What `read()` returned.
     */
    abstract public function apply(Builder $query, string|array $value): void;
}
