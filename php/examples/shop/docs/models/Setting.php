<?php

declare(strict_types=1);

namespace App\Models;

// #region panels/pages/gateway-key-column
use Illuminate\Database\Eloquent\Attributes\Hidden;
use Illuminate\Database\Eloquent\Model;

#[Hidden(['payment_gateway_key'])]
final class Setting extends Model
{
    public static function current(): self
    {
        return self::query()->firstOrFail();
    }

    protected function casts(): array
    {
        return [
            'free_shipping_threshold' => 'decimal:2',
            'payment_gateway_key' => 'encrypted',
        ];
    }
}
// #endregion panels/pages/gateway-key-column
