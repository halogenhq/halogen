<?php

declare(strict_types=1);

namespace Halogen\Tests\Fixtures\Ledger;

use Halogen\Action\Input;

final readonly class Settings implements Input
{
    public function __construct(public string $name, public ?string $token) {}
}
