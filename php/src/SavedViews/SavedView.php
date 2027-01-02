<?php

declare(strict_types=1);

namespace Halogen\SavedViews;

use Illuminate\Database\Eloquent\Attributes\Guarded;
use Illuminate\Database\Eloquent\Concerns\HasUlids;
use Illuminate\Database\Eloquent\Model;
use Illuminate\Support\Carbon;

/**
 * A list's state that a user keeps under a name.
 *
 * @property string $id
 * @property int|string $user_id
 * @property string $panel The panel's ID, with the tenant's key after it.
 * @property string $resource
 * @property string $name
 * @property array{query?: mixed, layout?: mixed} $state
 * @property bool $shared
 * @property bool $is_default
 * @property Carbon|null $created_at
 * @property Carbon|null $updated_at
 */
#[Guarded([])]
final class SavedView extends Model
{
    use HasUlids;

    protected $table = 'halogen_saved_views';

    /** @return array<string, string> */
    protected function casts(): array
    {
        return ['state' => 'array', 'shared' => 'boolean', 'is_default' => 'boolean'];
    }
}
