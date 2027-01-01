<?php

declare(strict_types=1);

namespace Docs\Models;

use Illuminate\Database\Eloquent\Model;

/**
 * @property int $amount In cents.
 * @property string $currency
 */
final class Refund extends Model
{
    protected function casts(): array
    {
        return ['amount' => 'integer'];
    }
}
