<?php

declare(strict_types=1);

namespace App\Models;

// #region resources/relation-managers/4
use Illuminate\Database\Eloquent\Model;
use Illuminate\Database\Eloquent\Relations\BelongsToMany;
use Illuminate\Database\Eloquent\Relations\MorphMany;

/**
 * A company that the shop buys stock from.
 *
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
    // #endregion resources/relation-managers/4

    // #region resources/relation-managers/supplier-notes-models
    /** @return MorphMany<Note, $this> */
    public function notes(): MorphMany
    {
        return $this->morphMany(Note::class, 'notable');
    }
    // #endregion resources/relation-managers/supplier-notes-models

    /** @return BelongsToMany<Store, $this> */
    public function stores(): BelongsToMany
    {
        return $this->belongsToMany(Store::class);
    }
}
