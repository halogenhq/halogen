<?php

declare(strict_types=1);

namespace Halogen\Translatable\Tests;

use Illuminate\Database\Eloquent\Model;

/** Translates nothing. */
final class Talk extends Model
{
    protected $table = 'meetups';
}
