<?php

declare(strict_types=1);

namespace Tests\Samples;

use App\Enums\Role;
use App\Models\Coupon;
use App\Models\Store;
use Docs\Policies\StorePolicy;
use Docs\Tenancy\AdminPanelProvider;
use Docs\Tenancy\CouponResource;
use Docs\Tenancy\User;
use Illuminate\Support\Facades\Gate;
use Tests\ServesPanel;

use function Pest\Laravel\actingAs;

/** Two stores with a coupon each, open to a member of the first. */
final class Stores
{
    public static function open(): void
    {
        config(['auth.providers.users.model' => User::class]);
        Gate::policy(Coupon::class, StorePolicy::class);
        Gate::before(fn (User $user): bool => true);
        ServesPanel::serve(new AdminPanelProvider(app())->panel()->resources([CouponResource::class]));
        foreach (['home', 'audio'] as $slug) {
            $store = Store::query()->forceCreate(['name' => ucfirst($slug), 'slug' => $slug]);
            Coupon::query()->forceCreate(['store_id' => $store->id, 'code' => strtoupper($slug).'10', 'percent_off' => 10]);
        }
        $member = User::query()->findOrFail(member(Role::Staff)->id);
        $member->stores()->attach(Store::query()->where('slug', 'home')->firstOrFail());
        actingAs($member);
    }
}
