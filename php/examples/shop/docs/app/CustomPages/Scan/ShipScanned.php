<?php

declare(strict_types=1);

namespace Docs\CustomPages\Scan;

// #region panels/pages/custom-pages-1
use App\Admin\OrderResource;
use App\Enums\OrderStatus;
use Illuminate\Http\JsonResponse;
use Illuminate\Http\Request;
use Illuminate\Support\Facades\Gate;

final class ShipScanned
{
    public function __invoke(Request $request, OrderResource $orders): JsonResponse
    {
        $request->validate(['number' => ['required', 'string']]);
        $number = (string) $request->string('number');
        $order = $orders->scopedQuery()->where('number', $number)->first()
            ?? abort(404, "No order #{$number}.");
        Gate::authorize('ship', $order);

        $order->forceFill(['status' => OrderStatus::Shipped, 'shipped_at' => now()])->save();

        return response()->json(['message' => "Order #{$order->number} shipped."]);
    }
}
// #endregion panels/pages/custom-pages-1
