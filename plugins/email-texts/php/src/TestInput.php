<?php

declare(strict_types=1);

namespace Halogen\EmailTexts;

use Halogen\Action\Input;

/** Where a test goes. */
final readonly class TestInput implements Input
{
    public function __construct(public string $address = '') {}
}
