<?php

declare(strict_types=1);

namespace Docs\CustomPages\Value;

use App\Admin\OrderResource;
use App\Models\Order;
use Halogen\Attributes\Slug;
use Halogen\CustomPage;
use Illuminate\Http\Request;

// #region panels/custom-pages/value
#[Slug('sales/{year}')]
final class SalesYearPage extends CustomPage
{
    private const int OPENED = 2021;

    public function __construct(private readonly OrderResource $orders) {}

    public function title(): string
    {
        return 'Sales of the year';
    }

    public function component(): string
    {
        return 'SalesYear';
    }

    public function ability(): string
    {
        return 'viewAny';
    }

    public function abilityModel(): string
    {
        return Order::class;
    }

    public function where(): array
    {
        return ['year' => '[0-9]{4}'];
    }

    public function props(Request $request): array
    {
        $year = (int) $request->route('year');
        abort_if($year < self::OPENED || $year > now()->year, 404);

        return [
            'year' => $year,
            'orders' => $this->orders->scopedQuery()->whereYear('placed_at', $year)->count(),
        ];
    }
}
// #endregion panels/custom-pages/value
