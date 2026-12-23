<?php

declare(strict_types=1);

namespace Docs\Models;

use Illuminate\Database\Eloquent\Model;
use Illuminate\Database\Eloquent\SoftDeletes;

/** A product that stays in the trash once it's deleted. */
final class Product extends Model
{
    use SoftDeletes;

    public function getRouteKeyName(): string
    {
        return 'slug';
    }
}
