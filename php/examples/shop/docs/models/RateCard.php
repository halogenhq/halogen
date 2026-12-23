<?php

declare(strict_types=1);

namespace App\Models;

use Illuminate\Database\Eloquent\Model;

/**
 * A carrier's service and the zone that it ships to, which the shipping service keeps.
 *
 * @property string $service
 * @property string $zone
 */
final class RateCard extends Model
{
    public $incrementing = false;

    protected $primaryKey = 'service';

    protected $keyType = 'string';
}
