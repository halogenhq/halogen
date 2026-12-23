<?php

declare(strict_types=1);

namespace App\Write;

use Halogen\Action\Input;

final readonly class Byline implements Input
{
    public function __construct(public string $name) {}
}
