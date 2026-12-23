<?php

declare(strict_types=1);

namespace Halogen\Tests\Parity;

use Halogen\Action\Input;

final readonly class ReadingTime implements Input
{
    public function __construct(public ?int $min, public ?int $max) {}
}
