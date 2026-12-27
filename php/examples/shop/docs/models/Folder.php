<?php

declare(strict_types=1);

namespace App\Models;

// #region resources/file-library/models
use Illuminate\Database\Eloquent\Model;
use Illuminate\Database\Eloquent\Relations\BelongsTo;

/** A folder of the library, on its own or in another one. */
final class Folder extends Model
{
    /** @return BelongsTo<self, $this> */
    public function parent(): BelongsTo
    {
        return $this->belongsTo(self::class);
    }
}
// #endregion resources/file-library/models
