<?php

declare(strict_types=1);

namespace Docs\Tables\Rates;

// #region tables/custom-data/1
use Illuminate\Database\Eloquent\Model;

/**
 * @property string $service
 * @property string $price
 * @property int $days
 */
final class ShippingRate extends Model
{
    protected $primaryKey = 'service';

    protected $keyType = 'string';

    public $incrementing = false;

    protected $guarded = [];

    /** @return array<string, string> */
    protected function casts(): array
    {
        return ['price' => 'decimal:2', 'days' => 'integer'];
    }
}
// #endregion tables/custom-data/1
