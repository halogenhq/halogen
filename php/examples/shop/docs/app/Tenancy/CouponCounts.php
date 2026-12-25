<?php

declare(strict_types=1);

namespace Docs\Tenancy;

// #region users-and-access/tenancy/outside-a-request
use App\Admin\CouponResource;
use App\Models\Store;
use Halogen\Tenancy\CurrentTenant;
use Illuminate\Console\Command;

final class CouponCounts extends Command
{
    protected $signature = 'coupons:count';

    public function handle(CurrentTenant $current): void
    {
        foreach (Store::query()->get() as $store) {
            $count = $current->run('admin', $store, fn (): int => app(CouponResource::class)->scopedQuery()->count());
            $this->line("{$store->name}: {$count}");
        }
    }
}
// #endregion users-and-access/tenancy/outside-a-request
