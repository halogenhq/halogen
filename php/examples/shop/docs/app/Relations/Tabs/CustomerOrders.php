<?php

declare(strict_types=1);

namespace Docs\Relations\Tabs;

use App\Admin\RelationManagers;
use Halogen\Action\CreateAction;
use Halogen\Eloquent\Columns;
use Halogen\Schema\Icon;
use Halogen\Schema\NavigationBadge;
use Halogen\Schema\Width;
use Illuminate\Database\Eloquent\Model;
use Illuminate\Support\Facades\Auth;

/** The orders of a customer, with what the page changes one part at a time. */
final class CustomerOrders extends RelationManagers\CustomerOrders
{
    // #region resources/managing-relationships/title
    public function title(): string
    {
        return 'Purchases';
    }

    public function icon(): Icon
    {
        return Icon::ShoppingBag;
    }
    // #endregion resources/managing-relationships/title

    // #region resources/managing-relationships/eager
    public function isEager(): bool
    {
        return true;
    }
    // #endregion resources/managing-relationships/eager

    // #region resources/managing-relationships/without-read-only
    public function isReadOnly(): bool
    {
        return false;
    }
    // #endregion resources/managing-relationships/without-read-only

    // #region resources/relation-managers/8
    public function badge(Model $customer): ?NavigationBadge
    {
        $orders = $customer->orders()->count();

        return $orders === 0 ? null : new NavigationBadge((string) $orders);
    }
    // #endregion resources/relation-managers/8

    // #region resources/managing-relationships/visible
    public function isVisible(Model $customer): bool
    {
        return $customer->deleted_at === null || Auth::user()?->isAdmin() === true;
    }
    // #endregion resources/managing-relationships/visible

    // #region resources/managing-relationships/slide-over
    public function headerActions(Columns $order): array
    {
        return [CreateAction::make()->slideOver()->modalWidth(Width::Lg)];
    }
    // #endregion resources/managing-relationships/slide-over

    // #region resources/managing-relationships/hooks
    #[\Override]
    public function mutateBeforeCreate(array $attributes): array
    {
        $attributes['user_id'] = Auth::id();

        return $attributes;
    }
    // #endregion resources/managing-relationships/hooks
}
