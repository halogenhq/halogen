<?php

declare(strict_types=1);

namespace Halogen\Tests\Fixtures\Workshop;

use Halogen\Action\Input;

final readonly class Spent implements Input
{
    public function __construct(public ?int $min, public ?int $max, public ?string $code = null) {}
}
