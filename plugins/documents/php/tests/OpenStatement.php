<?php

declare(strict_types=1);

namespace Halogen\Documents\Tests;

use Halogen\Documents\OpenDocument;

/** @extends OpenDocument<Order> */
final class OpenStatement extends OpenDocument
{
    protected string $document = Statement::class;
}
