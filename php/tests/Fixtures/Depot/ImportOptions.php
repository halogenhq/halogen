<?php

declare(strict_types=1);

namespace Halogen\Tests\Fixtures\Depot;

use Halogen\Action\Input;

final readonly class ImportOptions implements Input
{
    public function __construct(public bool $gifts = false) {}
}
