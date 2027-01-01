<?php

declare(strict_types=1);

namespace Halogen\Documents\Tests;

use Halogen\Documents\EmailDocument;

/** @extends EmailDocument<Order> */
final class EmailInvoice extends EmailDocument
{
    protected string $document = Invoice::class;
}
