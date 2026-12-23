<?php

declare(strict_types=1);

namespace Halogen\Collaboration;

use Halogen\Collaboration\Yjs\Update;

/** @internal */
final readonly class Draft
{
    public function __construct(public Update $state, public int $version) {}
}
