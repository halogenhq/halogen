<?php

declare(strict_types=1);

namespace Halogen\Documents\Tests;

use Halogen\Documents\Document;
use Halogen\Documents\DocumentDefinition;
use Halogen\Documents\KeptDocuments;

/**
 * An invoice that someone else makes again while it prints.
 *
 * @extends Document<Order>
 */
final class RivalInvoice extends Document
{
    public function definition(DocumentDefinition $document): DocumentDefinition
    {
        return $document->view('documents.invoice')
            ->dataUsing(function (Order $order): array {
                app(KeptDocuments::class)->remake(Invoice::class, $order);

                return ['order' => $order, 'title' => 'Invoice'];
            })
            ->kept();
    }

    public function id(): string
    {
        return 'invoice';
    }

    public function ability(): string
    {
        return 'openInvoice';
    }
}
