<?php

declare(strict_types=1);

namespace Docs\Models;

use Carbon\CarbonImmutable;
use Illuminate\Database\Eloquent\Model;

/**
 * @property CarbonImmutable $collect_at
 */
final class Pickup extends Model
{
    protected function casts(): array
    {
        return ['collect_at' => 'datetime'];
    }
}
