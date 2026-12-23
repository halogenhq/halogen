<?php

declare(strict_types=1);

namespace Halogen\Tests\Fixtures\Workshop;

use Halogen\Action\Input;

final readonly class Near implements Input
{
    /** @param list<string> $tags */
    public function __construct(public float $km, public Place $place, public ?Stage $stage = null, public array $tags = []) {}
}
