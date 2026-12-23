<?php

declare(strict_types=1);

namespace Docs\Models;

use Illuminate\Database\Eloquent\Model;

/**
 * The store's settings. No table holds them.
 *
 * @property list<array{string, string}> $support_hours
 */
final class Setting extends Model
{
    protected function casts(): array
    {
        return ['support_hours' => 'array'];
    }
}
