<?php

declare(strict_types=1);

namespace Halogen\Tests\Fixtures\Workshop;

use Halogen\Action\Input;

final readonly class Place implements Input
{
    public function __construct(public float $lat, public float $lng) {}
}
