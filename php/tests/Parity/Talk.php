<?php

declare(strict_types=1);

namespace Halogen\Tests\Parity;

use Halogen\Action\Input;

final readonly class Talk implements Input
{
    public function __construct(public string $title, public string $speaker) {}
}
