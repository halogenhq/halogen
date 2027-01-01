<?php

declare(strict_types=1);

namespace Halogen\Tests\Fixtures\Desk;

use Halogen\Action\Input;

final readonly class QuoteFeeInput implements Input
{
    public function __construct(public int $hours) {}
}
