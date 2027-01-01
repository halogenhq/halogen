<?php

declare(strict_types=1);

namespace Docs\RichText;

use App\Models\Order;
use Halogen\RichContent\RichContentRenderer;
use Illuminate\Contracts\Support\Htmlable;

final class OrderItemsMessage
{
    // #region forms/rich-editor/html-merge-tag
    /** The email's message, with the order's items as a view renders them. */
    public function message(Order $order, string $text, Htmlable $items): Htmlable
    {
        return RichContentRenderer::make()
            ->mergeTagsUsing(fn (string $tag): string|Htmlable|null => match ($tag) {
                'order_number' => $order->number,
                'items' => $items,
                default => null,
            })
            ->toHtml($text);
    }
    // #endregion forms/rich-editor/html-merge-tag
}
