<?php

declare(strict_types=1);

namespace Halogen\Action;

/** Removes a record's row of the join table, once the user confirms, where the related policy's `update` allows it. */
final class DetachAction extends BuiltinAction
{
    /** @internal */
    public function builtin(): string
    {
        return 'detach';
    }
}
