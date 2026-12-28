<?php

declare(strict_types=1);

namespace Halogen\Action;

/** Adds rows of the join table, for the related records that the user picks and whose policy's `update` allows it. */
final class AttachAction extends LinkAction
{
    /** @internal */
    public function builtin(): string
    {
        return 'attach';
    }
}
