<?php

declare(strict_types=1);

namespace Halogen\Action;

/** Gives the owner the related records that the user picks, where their policy's `update` allows it. */
final class AssociateAction extends LinkAction
{
    /** @internal */
    public function builtin(): string
    {
        return 'associate';
    }
}
