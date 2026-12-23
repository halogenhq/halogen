<?php

declare(strict_types=1);

namespace Halogen\Tests\Fixtures\Wire;

use Halogen\Action\Input;

final readonly class WiredProfileData implements Input
{
    public function __construct(public string $name) {}
}
