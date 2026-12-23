<?php

declare(strict_types=1);

namespace Halogen\Tests\Fixtures\Desk;

use Halogen\Action\Input;

final readonly class CopyAuthorInput implements Input
{
    /** @param list<int|string> $posts */
    public function __construct(public array $posts) {}
}
