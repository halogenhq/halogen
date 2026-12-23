<?php

declare(strict_types=1);

namespace Docs\Collaboration;

// #region panels/collaboration/discussions-4
use App\Enums\OrderStatus;
use App\Models\Order;
use Halogen\Eloquent\Columns;
use Halogen\Entries\TextEntry;
use Halogen\Form\Form;
use Halogen\Page;
use Halogen\Schema\Icon;

/** @extends Page<ShippingDesk> */
final class ShippingDeskPage extends Page
{
    protected string $data = ShippingDesk::class;

    public function ability(): string
    {
        return 'view-panel';
    }

    public function navigationIcon(): Icon
    {
        return Icon::Truck;
    }

    public function mount(): ShippingDesk
    {
        return new ShippingDesk(Order::query()->where('status', OrderStatus::Processing)->count());
    }

    public function form(Columns $desk): Form
    {
        return Form::make([
            TextEntry::make($desk->to_ship)->label('Orders to ship'),
        ]);
    }

    public function hasDiscussions(): bool
    {
        return true;
    }

    public function moderateDiscussionAbility(): string
    {
        return 'moderate-shipping-desk';
    }
}
// #endregion panels/collaboration/discussions-4
