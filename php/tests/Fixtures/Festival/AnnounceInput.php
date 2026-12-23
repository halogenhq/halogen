<?php

declare(strict_types=1);

namespace Halogen\Tests\Fixtures\Festival;

use Halogen\Action\Input;

final readonly class AnnounceInput implements Input
{
    /** @param list<array{name: string, topic?: string|null, photo?: string|null}> $lineup */
    public function __construct(public array $lineup = []) {}
}
