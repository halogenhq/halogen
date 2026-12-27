<?php

declare(strict_types=1);

namespace App\Models;

// #region resources/file-library/models
use Illuminate\Database\Eloquent\Model;
use Illuminate\Database\Eloquent\Relations\BelongsTo;

/** An email campaign, which opens with a picture of the library. */
final class Campaign extends Model
{
    /** @return BelongsTo<Asset, $this> */
    public function picture(): BelongsTo
    {
        return $this->belongsTo(Asset::class);
    }
}
// #endregion resources/file-library/models
