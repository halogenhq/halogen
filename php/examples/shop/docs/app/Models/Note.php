<?php

declare(strict_types=1);

namespace Docs\Models;

// #region resources/relation-managers/supplier-notes-models
use Illuminate\Database\Eloquent\Model;
use Illuminate\Database\Eloquent\Relations\MorphTo;

/** A note of the team's, on a supplier, or on nothing until someone files it. */
final class Note extends Model
{
    /** @return MorphTo<Model, $this> */
    public function notable(): MorphTo
    {
        return $this->morphTo();
    }
}
// #endregion resources/relation-managers/supplier-notes-models
