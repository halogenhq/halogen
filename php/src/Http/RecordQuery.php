<?php

declare(strict_types=1);

namespace Halogen\Http;

use Halogen\Eloquent\Conditions;
use Halogen\Resource;
use Halogen\Stores\StoreQuery;
use Illuminate\Database\Eloquent\Builder;
use Illuminate\Database\Eloquent\Model;

/** @internal */
final class RecordQuery
{
    /**
     * The record of a URL, if the user reaches it, and in the trash too unless the caller leaves that out.
     *
     * @param  \Halogen\Resource<Model>  $resource
     * @return Builder<Model>
     */
    public static function ofRoute(Resource $resource, string $key, bool $isInTrash = true): Builder
    {
        $query = $isInTrash ? $resource->reachedQuery() : $resource->scopedQuery();
        $model = $query->getModel();
        if ($query instanceof StoreQuery) {
            return self::whereKeyIs($query, $model->getKeyName(), $key);
        }

        /** @var Builder<Model> */
        return Conditions::takesKey($model, $model->getRouteKeyName(), $key)
            ? $model->resolveRouteBindingQuery($query, $key)
            : $query->whereRaw('1 = 0');
    }

    /**
     * Finds nothing by text for a numeric key, which PostgreSQL refuses and MySQL reads as the number that it starts with.
     *
     * @template TModel of Model
     *
     * @param  Builder<TModel>  $query
     * @return Builder<TModel>
     */
    public static function whereKeyIs(Builder $query, string $column, int|string $key): Builder
    {
        if ($query instanceof StoreQuery) {
            return $query->whereKey(Conditions::takesKey($query->getModel(), $column, $key) ? $key : []);
        }

        return Conditions::takesKey($query->getModel(), $column, $key)
            ? $query->where($query->qualifyColumn($column), $key)
            : $query->whereRaw('1 = 0');
    }
}
