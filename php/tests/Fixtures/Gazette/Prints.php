<?php

declare(strict_types=1);

namespace Halogen\Tests\Fixtures\Gazette;

use Halogen\Action\Input;

final readonly class Prints implements Input
{
    public function __construct(public string $print, public bool $sealed = false) {}
}
