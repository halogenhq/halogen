<?php

declare(strict_types=1);

namespace Halogen\Network;

use RuntimeException;

final class AddressRefused extends RuntimeException
{
    public function __construct(public readonly AddressProblem $problem, string $message)
    {
        parent::__construct($message);
    }
}
