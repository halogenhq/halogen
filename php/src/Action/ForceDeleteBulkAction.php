<?php

declare(strict_types=1);

namespace Halogen\Action;

/** Deletes the selected records of the trash that the policy's `forceDelete` allows for good, once the user confirms. */
final class ForceDeleteBulkAction extends BuiltinAction
{
    /** @internal */
    public function kind(): ActionKind
    {
        return ActionKind::Bulk;
    }

    /** @internal */
    public function builtin(): string
    {
        return 'force-delete';
    }
}
