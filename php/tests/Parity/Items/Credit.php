<?php

declare(strict_types=1);

namespace Halogen\Tests\Parity\Items;

use Halogen\Action\Input;

final readonly class Credit implements Input
{
    public function __construct(public ?string $name = null, public ?string $role = null) {}
}
