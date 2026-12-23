<?php

declare(strict_types=1);

namespace Docs\Models;

use App\Models\Product;
use Illuminate\Database\Eloquent\Model;
use Illuminate\Database\Eloquent\Relations\BelongsToMany;

/**
 * @property string|null $website
 */
final class Supplier extends Model
{
    // #region forms/repeater/join-rows
    /** @return BelongsToMany<Product, $this, Supply> */
    public function products(): BelongsToMany
    {
        return $this->belongsToMany(Product::class)->using(Supply::class)->withPivot('preferred', 'lead_time_days');
    }
    // #endregion forms/repeater/join-rows
}
