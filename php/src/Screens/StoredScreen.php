<?php

declare(strict_types=1);

namespace Halogen\Screens;

use Illuminate\Database\Eloquent\Attributes\Guarded;
use Illuminate\Database\Eloquent\Concerns\HasUlids;
use Illuminate\Database\Eloquent\Model;
use Illuminate\Support\Carbon;

/**
 * A screen that a user saved: queries alone, which each viewer's reads resolve.
 *
 * @property string $id
 * @property string $panel The panel's ID, with the tenant's key after it.
 * @property int|string $user_id
 * @property string $title
 * @property array<string, mixed> $screen The contract's `Screen`.
 * @property bool $shared
 * @property bool $pinned
 * @property Carbon $created_at
 * @property Carbon $updated_at
 */
#[Guarded([])]
final class StoredScreen extends Model
{
    use HasUlids;

    protected $table = 'halogen_screens';

    /** @return array<string, string> */
    protected function casts(): array
    {
        return ['title' => 'encrypted', 'screen' => 'encrypted:array', 'shared' => 'boolean', 'pinned' => 'boolean'];
    }
}
