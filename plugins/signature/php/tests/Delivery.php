<?php

declare(strict_types=1);

namespace Halogen\Signature\Tests;

use Illuminate\Database\Eloquent\Attributes\UsePolicy;
use Illuminate\Database\Eloquent\Model;

/**
 * @property int $id
 * @property string $title
 */
#[UsePolicy(CarriedPolicy::class)]
final class Delivery extends Model
{
    public $timestamps = false;

    protected $guarded = [];
}
