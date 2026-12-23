<?php

declare(strict_types=1);

namespace Docs\Models;

use Illuminate\Database\Eloquent\Model;

/**
 * @property float $weight In grams.
 */
final class Parcel extends Model
{
    protected function casts(): array
    {
        return ['weight' => 'float'];
    }
}
