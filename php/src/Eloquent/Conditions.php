<?php

declare(strict_types=1);

namespace Halogen\Eloquent;

use Closure;
use Illuminate\Database\Eloquent\Builder;
use Illuminate\Database\Eloquent\Concerns\HasUuids;
use Illuminate\Database\Eloquent\Model;
use Illuminate\Support\Str;
use LogicException;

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

    /**
     * Narrows the query as the closure does. The query's own conditions come last, past what the closure can loosen.
     *
     * @template TModel of Model
     *
     * @param  Builder<TModel>  $query
     * @return Builder<TModel>
     */
    public static function narrowed(Builder $query, Closure $narrow): Builder
    {
        $base = $query->getQuery();
        [$wheres, $bindings] = [$base->wheres, $base->getRawBindings()['where']];
        $base->wheres = [];
        $base->setBindings([], 'where');
        $narrowed = $narrow($query);
        if (! $narrowed instanceof Builder || $narrowed->getModel()::class !== $query->getModel()::class) {
            throw new LogicException('`queryUsing()` returns the query of '.$query->getModel()::class.' that it takes.');
        }
        /** @var Builder<TModel> $narrowed */
        self::grouped($narrowed)->getQuery()->mergeWheres($wheres, $bindings);

        return self::grouped($narrowed);
    }

    /** Whether the column can hold the key: text is none of a numeric key's, nor of a UUID's, which PostgreSQL refuses to compare. */
    public static function takesKey(Model $model, string $column, int|string $key): bool
    {
        if (in_array(HasUuids::class, class_uses_recursive($model), true) && in_array($column, $model->uniqueIds(), true)) {
            return Str::isUuid($key);
        }
        $isNumber = $column === $model->getKeyName() && in_array($model->getKeyType(), ['int', 'integer'], true);

        // "+1" and " 1" would name the record a second time.
        return $isNumber ? (string) (int) $key === (string) $key : Str::isUuid($key) || ! TableColumns::isUuid($model, $column);
    }
}
