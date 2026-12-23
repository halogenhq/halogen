<?php

declare(strict_types=1);

namespace Docs\Models;

// #region resources/relation-managers/4
// #region forms/repeater/join-rows
use Illuminate\Database\Eloquent\Relations\Pivot;

/**
 * @property bool $preferred
 * @property int|null $lead_time_days
 */
final class Supply extends Pivot
{
    protected $table = 'product_supplier';

    protected function casts(): array
    {
        return ['preferred' => 'boolean', 'lead_time_days' => 'integer'];
    }
}
// #endregion forms/repeater/join-rows
// #endregion resources/relation-managers/4
