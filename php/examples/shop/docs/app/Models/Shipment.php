<?php

declare(strict_types=1);

namespace Docs\Models;

use Illuminate\Database\Eloquent\Model;

/**
 * @property float $weight_kg
 */
final class Shipment extends Model
{
    protected function casts(): array
    {
        return ['weight_kg' => 'float'];
    }
}
