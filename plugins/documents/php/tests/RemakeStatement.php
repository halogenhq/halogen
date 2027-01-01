<?php

declare(strict_types=1);

namespace Halogen\Documents\Tests;

use Halogen\Documents\RemakeDocument;

/** @extends RemakeDocument<Order> */
final class RemakeStatement extends RemakeDocument
{
    protected string $document = Statement::class;
}
