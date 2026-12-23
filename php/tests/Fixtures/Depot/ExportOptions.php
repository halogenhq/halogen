<?php

declare(strict_types=1);

namespace Halogen\Tests\Fixtures\Depot;

use Halogen\Action\Input;

final readonly class ExportOptions implements Input
{
    public function __construct(public bool $mask = false) {}
}
