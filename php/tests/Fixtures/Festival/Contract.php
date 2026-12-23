<?php

declare(strict_types=1);

namespace Halogen\Tests\Fixtures\Festival;

use Halogen\Action\Input;

final readonly class Contract implements Input
{
    public function __construct(public string $party, public ?int $fee = null) {}
}
