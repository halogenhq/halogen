<?php

declare(strict_types=1);

namespace Halogen\Action;

/** @internal */
final readonly class BoundGroup
{
    /** @param list<BoundAction|BoundGroup> $items */
    public function __construct(public ActionGroup $group, public array $items) {}
}
