<?php

declare(strict_types=1);

namespace Halogen\Http;

use Illuminate\Database\Eloquent\Builder;
use Illuminate\Database\Eloquent\Model;

/** @internal */
final class RecordQuery
{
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
        $model = $query->getModel();
        $isNumber = $column === $model->getKeyName() && in_array($model->getKeyType(), ['int', 'integer'], true);

        return $isNumber && filter_var($key, FILTER_VALIDATE_INT) === false
            ? $query->whereRaw('1 = 0')
            : $query->where($model->qualifyColumn($column), $key);
    }
}
