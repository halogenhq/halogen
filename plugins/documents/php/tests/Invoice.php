<?php

declare(strict_types=1);

namespace Halogen\Documents\Tests;

use Halogen\Documents\Document;
use Halogen\Documents\DocumentDefinition;
use Halogen\Documents\KeptDocument;

/** @extends Document<Order> */
final class Invoice extends Document
{
    public function definition(DocumentDefinition $document): DocumentDefinition
    {
        return $document->label('Invoice')
            ->pluralLabel('Invoices')
            ->view('documents.invoice')
            ->dataUsing(fn (Order $order): array => ['order' => $order, 'title' => app()->getLocale() === 'vi' ? 'Hóa đơn' : 'Invoice'])
            ->fileNameUsing(fn (Order $order): string => "Invoice {$order->number}")
            ->localeUsing(fn (Order $order): ?string => $order->locale)
            ->kept()
            ->retention(365)
            ->recipientUsing(fn (Order $order): ?string => $order->email)
            ->mailUsing(fn (Order $order, KeptDocument $file): InvoiceMail => new InvoiceMail($order, $file));
    }

    public function ability(): string
    {
        return 'openInvoice';
    }

    public function changesAbility(): string
    {
        return 'changeInvoice';
    }
}
