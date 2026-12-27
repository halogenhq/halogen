<?php

declare(strict_types=1);

namespace Halogen\Maps\Tests;

use Illuminate\Database\Eloquent\Attributes\UsePolicy;
use Illuminate\Database\Eloquent\Model;

/**
 * @property int $id
 * @property string $name
 * @property float|null $latitude
 * @property float|null $longitude
 * @property numeric-string|null $gate_latitude
 * @property numeric-string|null $gate_longitude
 */
#[UsePolicy(VenuePolicy::class)]
final class Venue extends Model
{
    public $timestamps = false;

    protected $guarded = [];

    protected function casts(): array
    {
        return ['latitude' => 'float', 'longitude' => 'float', 'gate_latitude' => 'decimal:6', 'gate_longitude' => 'decimal:6'];
    }
}
