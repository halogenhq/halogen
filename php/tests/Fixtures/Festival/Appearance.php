<?php

declare(strict_types=1);

namespace Halogen\Tests\Fixtures\Festival;

use Illuminate\Database\Eloquent\Relations\Pivot;

/**
 * @property int $fee
 * @property string $stage
 */
final class Appearance extends Pivot
{
    /** @return array<string, string> */
    protected function casts(): array
    {
        return ['fee' => 'integer'];
    }
}
