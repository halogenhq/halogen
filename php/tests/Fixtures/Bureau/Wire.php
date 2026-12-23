<?php

declare(strict_types=1);

namespace Halogen\Tests\Fixtures\Bureau;

use Halogen\Action\Input;

final readonly class Wire implements Input
{
    public function __construct(public string $source = 'Agency') {}
}
