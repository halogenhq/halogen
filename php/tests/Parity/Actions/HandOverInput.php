<?php

declare(strict_types=1);

namespace Halogen\Tests\Parity\Actions;

use Halogen\Action\Input;

final readonly class HandOverInput implements Input
{
    public function __construct(public string $reason) {}
}
