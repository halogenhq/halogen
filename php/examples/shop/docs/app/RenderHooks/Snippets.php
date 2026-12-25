<?php

declare(strict_types=1);

namespace Docs\RenderHooks;

use App\Admin\ProductResource;
use App\Enums\OrderStatus;
use App\Models\Order;
use App\Models\Product;
use App\Models\User;
use Halogen\AssetModule;
use Halogen\HookComponent;
use Halogen\HookPage;
use Halogen\Panel;
use Halogen\React\React;
use Halogen\Schema\PageComponent;
use Halogen\Schema\RenderHook;

final class Snippets
{
    public static function loginHelp(): Panel
    {
        return Panel::make('admin')
            ->renderer(React::class)
            ->accessFor('open-admin')
            // #region extending/render-hooks/2
            ->renderHooks([
                HookComponent::make(RenderHook::LoginFormAfter, 'LoginHelp')->props(['contact' => 'olivia@example.com']),
            ])
            ->assetModules([AssetModule::make('/halogen/elements.js')->components(['LoginHelp'])]);
        // #endregion extending/render-hooks/2
    }

    public static function priceNote(): Panel
    {
        return Panel::make('admin')
            ->renderer(React::class)
            ->accessFor('open-admin')
            // #region extending/render-hooks/3
            ->resources([ProductResource::class])
            ->renderHooks([
                HookComponent::make(RenderHook::PageHeaderHeadingAfter, 'PriceNote')
                    ->props(['text' => 'Prices include sales tax.'])
                    ->resources([ProductResource::class])
                    ->pages([PageComponent::ResourcesCreate, PageComponent::ResourcesEdit]),
            ])
            ->assetModules([AssetModule::make('/halogen/elements.js')->components(['PriceNote'])]);
        // #endregion extending/render-hooks/3
    }

    public static function ordersToShip(): Panel
    {
        return Panel::make('admin')
            ->renderer(React::class)
            ->accessFor('open-admin')
            // #region extending/render-hooks/4
            ->renderHooks([
                HookComponent::make(RenderHook::TopbarEnd, 'OrdersToShip')
                    ->propsUsing(fn (User $user, HookPage $page): array => [
                        'count' => Order::query()->whereIn('status', [OrderStatus::Pending, OrderStatus::Processing])->count(),
                    ])
                    ->visibleFor('viewAny', Order::class),
            ])
            ->assetModules([AssetModule::make('/halogen/elements.js')->components(['OrdersToShip'])]);
        // #endregion extending/render-hooks/4
    }

    public static function productSales(): Panel
    {
        return Panel::make('admin')
            ->renderer(React::class)
            ->accessFor('open-admin')
            // #region extending/render-hooks/5
            ->resources([ProductResource::class])
            ->renderHooks([
                HookComponent::make(RenderHook::PageHeaderHeadingAfter, 'ProductSales')
                    ->propsUsing(fn (User $user, HookPage $page): array => [
                        'orderLines' => $page->record instanceof Product ? $page->record->orderItems()->count() : 0,
                    ])
                    ->resources([ProductResource::class])
                    ->pages([PageComponent::ResourcesEdit]),
            ])
            ->assetModules([AssetModule::make('/halogen/elements.js')->components(['ProductSales'])]);
        // #endregion extending/render-hooks/5
    }
}
