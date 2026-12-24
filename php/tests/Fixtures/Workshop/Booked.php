<?php

declare(strict_types=1);

namespace Halogen\Tests\Fixtures\Workshop;

use Halogen\Action\Input;

final readonly class Booked implements Input
{
    public function __construct(public ?int $mechanic_id = null, public ?int $minutes = null, public ?string $code = null) {}
}
