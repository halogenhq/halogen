<?php

declare(strict_types=1);

namespace Halogen\Action;

/** Deletes a record of the trash for good, with its files, once the user confirms, where the policy's `forceDelete` allows it. */
final class ForceDeleteAction extends BuiltinAction
{
    /** @internal */
    public function builtin(): string
    {
        return 'force-delete';
    }
}
