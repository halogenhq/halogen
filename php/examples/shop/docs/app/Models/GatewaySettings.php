<?php

declare(strict_types=1);

namespace Docs\Models;

// #region forms/text-input/secret
use Illuminate\Database\Eloquent\Model;

/**
 * @property string|null $payment_gateway_key
 */
final class GatewaySettings extends Model
{
    protected $hidden = ['payment_gateway_key'];

    protected function casts(): array
    {
        return ['payment_gateway_key' => 'encrypted'];
    }
}
// #endregion forms/text-input/secret
