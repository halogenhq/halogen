<?php

declare(strict_types=1);

namespace Halogen\Signature\Tests;

use Illuminate\Database\Eloquent\Attributes\UsePolicy;
use Illuminate\Database\Eloquent\Concerns\HasUlids;
use Illuminate\Database\Eloquent\Model;

/**
 * @property string $id
 * @property string $title
 */
#[UsePolicy(CarriedPolicy::class)]
final class Crate extends Model
{
    use HasUlids;

    public $timestamps = false;

    protected $guarded = [];
}
