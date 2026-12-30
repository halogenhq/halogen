<?php

declare(strict_types=1);

namespace Halogen\Tests\Fixtures\Faults;

use Illuminate\Database\Eloquent\Model;

/** @property string $name */
final class Envoy extends Model
{
    protected $connection = 'embassy';

    protected $table = 'users';
}
