<?php

declare(strict_types=1);

namespace Halogen\Tests\Fixtures\Festival;

use Halogen\Action\Input;

final readonly class Terms implements Input
{
    /** @param array<string, mixed> $details */
    public function __construct(public string $party, public array $details = []) {}
}
