<?php

declare(strict_types=1);

namespace Docs\Tenancy;

// #region users-and-access/tenancy/set-up-4
use App\Models\Coupon;
use Halogen\Tenancy\CurrentTenant;

final readonly class StoreReport
{
    public function __construct(private CurrentTenant $current) {}

    public function coupons(): int
    {
        return Coupon::query()->where('store_id', $this->current->get()?->getKey())->count();
    }
}
// #endregion users-and-access/tenancy/set-up-4
