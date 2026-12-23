<?php

declare(strict_types=1);

namespace Docs\Models;

// #region forms/relationship-select/morph-to-select-carousel-model
use Illuminate\Database\Eloquent\Model;
use Illuminate\Database\Eloquent\Relations\MorphTo;

/** A slide of the home page's carousel, which opens a product or a category. */
final class Slide extends Model
{
    /** @return MorphTo<Model, $this> */
    public function target(): MorphTo
    {
        return $this->morphTo();
    }
}
// #endregion forms/relationship-select/morph-to-select-carousel-model
