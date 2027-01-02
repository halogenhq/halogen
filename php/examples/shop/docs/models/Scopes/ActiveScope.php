<?php

declare(strict_types=1);

namespace App\Models\Scopes;

use App\Enums\ProductStatus;
use App\Models\Product;
use Illuminate\Database\Eloquent\Builder;
use Illuminate\Database\Eloquent\Model;
use Illuminate\Database\Eloquent\Scope;

/**
 * Keeps what the store doesn't sell off its pages.
 *
 * @implements Scope<Product>
 */
final class ActiveScope implements Scope
{
    public function apply(Builder $builder, Model $model): void
    {
        $builder->where($model->qualifyColumn('status'), ProductStatus::Active);
    }
}
