<?php

declare(strict_types=1);

namespace Docs\Models;

// #region forms/relationship-select/morph-to-select-banner-model
use Illuminate\Database\Eloquent\Model;
use Illuminate\Database\Eloquent\Relations\MorphTo;

/**
 * @property string $heading
 * @property string $target_type
 * @property int $target_id
 */
final class Banner extends Model
{
    /** @return MorphTo<Model, $this> */
    public function target(): MorphTo
    {
        return $this->morphTo();
    }
}
// #endregion forms/relationship-select/morph-to-select-banner-model
