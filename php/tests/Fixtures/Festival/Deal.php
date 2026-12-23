<?php

declare(strict_types=1);

namespace Halogen\Tests\Fixtures\Festival;

use Halogen\Action\Input;

final readonly class Deal implements Input
{
    /** @param list<array{name: string, code?: string}> $guests */
    public function __construct(public string $party, public ?string $pin = null, public array $guests = []) {}
}
