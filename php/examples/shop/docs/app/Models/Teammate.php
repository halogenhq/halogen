<?php

declare(strict_types=1);

namespace Docs\Models;

// #region resources/managing-relationships/associate
use App\Models\Order;
use Illuminate\Database\Eloquent\Model;
use Illuminate\Database\Eloquent\Relations\HasMany;

/** A member of the team, with the orders they took by phone. */
final class Teammate extends Model
{
    protected $table = 'users';

    /** @return HasMany<Order, $this> */
    public function phoneOrders(): HasMany
    {
        return $this->hasMany(Order::class, 'user_id');
    }
}
// #endregion resources/managing-relationships/associate
