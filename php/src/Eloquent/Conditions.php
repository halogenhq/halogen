<?php

declare(strict_types=1);

namespace Halogen\Eloquent;

use Illuminate\Database\Eloquent\Builder;
use Illuminate\Database\Eloquent\Model;

/** @internal */
final class Conditions
{
    /**
     * Puts the query's conditions in parentheses, since one that ends in `orWhere()` would let through whatever a later
     * condition asks for.
     *
     * @template TModel of Model
     *
     * @param  Builder<TModel>  $query
     * @return Builder<TModel>
     */
    public static function grouped(Builder $query): Builder
    {
        $base = $query->getQuery();
        if ($base->wheres !== []) {
            $group = $base->forNestedWhere();
            $group->mergeWheres($base->wheres, $base->getRawBindings()['where']);
            $base->wheres = [];
            $base->setBindings([], 'where')->addNestedWhereQuery($group);
        }

        return $query;
    }
}
