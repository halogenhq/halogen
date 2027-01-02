<?php

declare(strict_types=1);

namespace Halogen\DashboardLayouts;

use Illuminate\Database\Eloquent\Attributes\Guarded;
use Illuminate\Database\Eloquent\Concerns\HasUlids;
use Illuminate\Database\Eloquent\Model;
use Illuminate\Support\Carbon;

/**
 * How a user arranges a dashboard.
 *
 * @property string $id
 * @property int|string $user_id
 * @property string $panel The panel's ID, with the tenant's key after it.
 * @property string $dashboard Its path under the panel, which is empty for the home.
 * @property array<mixed> $widgets
 * @property Carbon|null $created_at
 * @property Carbon|null $updated_at
 */
#[Guarded([])]
final class DashboardLayout extends Model
{
    use HasUlids;

    protected $table = 'halogen_dashboard_layouts';

    /** @return array<string, string> */
    protected function casts(): array
    {
        return ['widgets' => 'array'];
    }
}
