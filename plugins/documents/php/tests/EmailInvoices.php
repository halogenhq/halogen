<?php

declare(strict_types=1);

namespace Halogen\Documents\Tests;

use Halogen\Documents\EmailDocuments;

/** @extends EmailDocuments<Order> */
final class EmailInvoices extends EmailDocuments
{
    protected string $document = Invoice::class;
}
