<?php

declare(strict_types=1);

namespace Docs\Widgets;

// #region widgets/index/custom-widget
use App\Enums\OrderStatus;
use App\Models\Order;
use Halogen\Widgets\Context;
use Halogen\Widgets\CustomWidget;

final class PackingLine extends CustomWidget
{
    public function component(): string
    {
        return 'PackingLine';
    }

    public function heading(Context $context): string
    {
        return 'Packing line';
    }

    public function content(Context $context): array
    {
        $orders = $context->scope(Order::query());

        return [
            'pending' => $orders->clone()->where('status', OrderStatus::Pending)->count(),
            'processing' => $orders->clone()->where('status', OrderStatus::Processing)->count(),
        ];
    }

    public function isLoadedWhenVisible(): bool
    {
        return true;
    }
}
// #endregion widgets/index/custom-widget
