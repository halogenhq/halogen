<?php

declare(strict_types=1);

namespace Docs\Models;

use Illuminate\Database\Eloquent\Model;
use Illuminate\Database\Eloquent\Relations\HasMany;

final class Carousel extends Model
{
    // #region forms/relationship-select/morph-to-select-carousel-model
    /** @return HasMany<Slide, $this> */
    public function slides(): HasMany
    {
        return $this->hasMany(Slide::class);
    }
    // #endregion forms/relationship-select/morph-to-select-carousel-model
}
