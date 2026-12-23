<?php

declare(strict_types=1);

namespace Halogen\Action;

use Closure;

/** @internal */
final readonly class Configured implements Item
{
    /** @param class-string<HasDefinition<*, *>> $action */
    public function __construct(public string $action, public Closure $configure) {}
}
