<?php

declare(strict_types=1);

namespace Halogen\Tests\Fixtures\Studio;

use Illuminate\Database\Eloquent\Model;

/**
 * What a carrier asks for a parcel, which no table of the database keeps.
 *
 * @property string $service
 * @property string $price
 * @property int|null $days
 * @property string|null $margin
 */
final class Rate extends Model
{
    public $incrementing = false;

    protected $primaryKey = 'service';

    protected $keyType = 'string';

    protected $guarded = [];

    /** @return array<string, string> */
    protected function casts(): array
    {
        return ['price' => 'decimal:2', 'days' => 'integer'];
    }
}
