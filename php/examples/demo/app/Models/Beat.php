<?php

declare(strict_types=1);

namespace App\Models;

use Carbon\CarbonImmutable;
use Illuminate\Database\Eloquent\Relations\Pivot;

/**
 * A section that a staff member covers.
 *
 * @property bool $lead_editor
 * @property CarbonImmutable|null $since
 */
final class Beat extends Pivot
{
    protected $table = 'category_user';

    protected function casts(): array
    {
        return ['lead_editor' => 'boolean', 'since' => 'date'];
    }
}
