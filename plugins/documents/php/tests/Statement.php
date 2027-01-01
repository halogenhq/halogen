<?php

declare(strict_types=1);

namespace Halogen\Documents\Tests;

use Halogen\Documents\Document;
use Halogen\Documents\DocumentDefinition;

/**
 * A customer's statement of a month, which each opening makes again.
 *
 * @extends Document<Order>
 */
final class Statement extends Document
{
    public function definition(DocumentDefinition $document): DocumentDefinition
    {
        return $document->view('documents.statement')
            ->dataUsing(fn (Order $order, string $month): array => ['customer' => $order->customer, 'month' => $month])
            ->keysUsing('Month', fn (): array => ['2026-12' => 'December 2026', '2026-11' => 'November 2026']);
    }

    public function ability(): string
    {
        return 'openInvoice';
    }
}
