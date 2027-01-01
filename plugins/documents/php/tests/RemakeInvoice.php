<?php

declare(strict_types=1);

namespace Halogen\Documents\Tests;

use Halogen\Documents\RemakeDocument;

/** @extends RemakeDocument<Order> */
final class RemakeInvoice extends RemakeDocument
{
    protected string $document = Invoice::class;
}
