<?php

declare(strict_types=1);

namespace Halogen\Tests\Fixtures\Depot;

use Halogen\Action\Input;

final readonly class PackInput implements Input
{
    public function __construct(public string $note, public ?string $password = null) {}
}
