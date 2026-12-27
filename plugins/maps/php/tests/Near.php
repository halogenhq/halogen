<?php

declare(strict_types=1);

namespace Halogen\Maps\Tests;

use Halogen\Action\Input;

final readonly class Near implements Input
{
    public function __construct(public float $latitude, public float $longitude) {}
}
