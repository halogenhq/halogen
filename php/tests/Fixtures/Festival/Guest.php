<?php

declare(strict_types=1);

namespace Halogen\Tests\Fixtures\Festival;

use Halogen\Action\Input;

final readonly class Guest implements Input
{
    public function __construct(public string $name, public ?string $code = null) {}
}
