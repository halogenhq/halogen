<?php

declare(strict_types=1);

namespace Halogen\Documents\Tests;

use Halogen\Documents\EmailDocument;

/** @extends EmailDocument<Order> */
final class EmailStatement extends EmailDocument
{
    protected string $document = Statement::class;
}
