<?php

declare(strict_types=1);

namespace Halogen\Tests\Fixtures\Lounge;

use Halogen\Action\Input;

final readonly class SignUpData implements Input
{
    public function __construct(public string $name, public string $email) {}
}
