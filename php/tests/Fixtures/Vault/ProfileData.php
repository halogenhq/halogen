<?php

declare(strict_types=1);

namespace Halogen\Tests\Fixtures\Vault;

use Halogen\Action\Input;

final readonly class ProfileData implements Input
{
    public function __construct(public string $name) {}
}
