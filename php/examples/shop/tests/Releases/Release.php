<?php

declare(strict_types=1);

namespace Tests\Releases;

use Illuminate\Database\Eloquent\Attributes\Unguarded;
use Illuminate\Database\Eloquent\Model;

/**
 * @property int $id
 * @property string $name
 * @property string $version
 * @property int $lock_version
 */
#[Unguarded]
final class Release extends Model
{
    public $timestamps = false;
}
