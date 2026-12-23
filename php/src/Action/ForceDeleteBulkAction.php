<?php

declare(strict_types=1);

namespace Halogen\Action;

/** Deletes the selected records of the trash that the policy's `forceDelete` allows for good, once the user confirms. */
final class ForceDeleteBulkAction extends BuiltinAction
{
    public function kind(): ActionKind
    {
        return ActionKind::Bulk;
    }

    public function builtin(): string
    {
        return 'force-delete';
    }
}
