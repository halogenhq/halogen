<?php

declare(strict_types=1);

namespace Docs\CustomPages\Query;

use App\Admin\OrderResource;
use App\Enums\OrderStatus;
use App\Models\Order;
use Docs\CustomPages\Scan\ShipScanned;
use Halogen\CustomPage;
use Halogen\Schema\Icon;
use Illuminate\Http\Request;

final class ScanToShipPage extends CustomPage
{
    public function __construct(private readonly OrderResource $orders) {}

    public function ability(): string
    {
        return 'viewAny';
    }

    public function abilityModel(): string
    {
        return Order::class;
    }

    public function title(): string
    {
        return 'Scan to ship';
    }

    public function navigationIcon(): Icon
    {
        return Icon::ScanBarcode;
    }

    public function navigationGroup(): string
    {
        return 'Sales';
    }

    public function component(): string
    {
        return 'ScanToShip';
    }

    // #region panels/pages/custom-pages-2
    public function props(Request $request): array
    {
        $hours = min(max($request->integer('hours', 12), 1), 72);
        $shipped = $this->orders->scopedQuery()
            ->where('status', OrderStatus::Shipped)
            ->where('shipped_at', '>=', now()->subHours($hours))
            ->latest('shipped_at')
            ->get();

        return [
            'shipped' => $shipped->map(fn (Order $order): array => [
                'number' => $order->number,
                'shippingCountry' => $order->shipping_country,
            ]),
            'shipUrl' => self::handlerUrl('ship'),
        ];
    }
    // #endregion panels/pages/custom-pages-2

    public function handlers(): array
    {
        return ['ship' => ShipScanned::class];
    }
}
