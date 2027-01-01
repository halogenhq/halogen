<?php

declare(strict_types=1);

namespace Halogen\Documents\Tests;

use Halogen\Documents\OpenDocuments;

/** @extends OpenDocuments<Order> */
final class OpenInvoices extends OpenDocuments
{
    protected string $document = Invoice::class;
}
