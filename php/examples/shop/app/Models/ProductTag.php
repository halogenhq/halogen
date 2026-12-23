<?php

declare(strict_types=1);

namespace App\Models;

use Illuminate\Database\Eloquent\Relations\Pivot;

/** The team chose a curated tag, and the import found the others. */
final class ProductTag extends Pivot
{
    protected function casts(): array
    {
        return ['curated' => 'boolean'];
    }
}
