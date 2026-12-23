<?php

declare(strict_types=1);

namespace Halogen\Tests\Parity\Items;

use Halogen\Action\Input;

final readonly class Figure implements Input
{
    public function __construct(public ?string $caption = null) {}
}
