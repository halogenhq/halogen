<?php

declare(strict_types=1);

namespace App\Models;

// #region resources/file-library/models
use Illuminate\Database\Eloquent\Model;
use Illuminate\Database\Eloquent\Relations\BelongsTo;

/**
 * A picture that many records may use.
 *
 * @property string $file The path of the picture on the `public` disk.
 */
final class Asset extends Model
{
    /** @return BelongsTo<Folder, $this> */
    public function folder(): BelongsTo
    {
        return $this->belongsTo(Folder::class);
    }
}
// #endregion resources/file-library/models
