<?php

declare(strict_types=1);

namespace Halogen\Signature\Tests;

use Illuminate\Database\Eloquent\Attributes\UsePolicy;
use Illuminate\Database\Eloquent\Concerns\HasUuids;
use Illuminate\Database\Eloquent\Model;
use Illuminate\Database\Eloquent\SoftDeletes;

/**
 * @property string $id
 * @property string $title
 */
#[UsePolicy(CarriedPolicy::class)]
final class Parcel extends Model
{
    use HasUuids, SoftDeletes;

    public $timestamps = false;

    protected $guarded = [];
}
