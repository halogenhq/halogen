<?php

declare(strict_types=1);

namespace Halogen\Tests\Fixtures\Desk;

use Halogen\Action\Input;

final readonly class AssignInput implements Input
{
    public function __construct(public int $author_id, public string $token, public ?float $fee = null) {}
}
