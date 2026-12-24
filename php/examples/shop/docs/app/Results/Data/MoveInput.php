<?php

declare(strict_types=1);

namespace Docs\Results\Data;

use Halogen\Action\Input;

final readonly class MoveInput implements Input
{
    public function __construct(public string $shelf) {}
}
