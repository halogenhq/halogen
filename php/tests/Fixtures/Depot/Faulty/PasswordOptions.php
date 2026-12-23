<?php

declare(strict_types=1);

namespace Halogen\Tests\Fixtures\Depot\Faulty;

use Halogen\Action\Input;

final readonly class PasswordOptions implements Input
{
    public function __construct(public string $password = '') {}
}
