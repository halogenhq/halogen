<?php

declare(strict_types=1);

namespace Halogen\Tests\Parity;

use Halogen\Action\Input;

final readonly class Credit implements Input
{
    public function __construct(public string $name, public string $role) {}
}
