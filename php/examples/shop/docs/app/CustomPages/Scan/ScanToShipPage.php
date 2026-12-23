<?php

declare(strict_types=1);

namespace Docs\CustomPages\Scan;

// #region panels/pages/custom-pages-1
use App\Admin\OrderResource;
use App\Enums\OrderStatus;
use App\Models\Order;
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

    public function props(Request $request): array
    {
        $shipped = $this->orders->scopedQuery()
            ->where('status', OrderStatus::Shipped)
            ->where('shipped_at', '>=', now()->subHours(12))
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

    public function handlers(): array
    {
        return ['ship' => ShipScanned::class];
    }
}
// #endregion panels/pages/custom-pages-1
