<?php

declare(strict_types=1);

namespace Halogen\Action;

/** Deletes the selected records that the policy's `delete` allows, once the user confirms. */
final class DeleteBulkAction extends BuiltinAction
{
    /** @internal */
    public function kind(): ActionKind
    {
        return ActionKind::Bulk;
    }

    /** @internal */
    public function builtin(): string
    {
        return 'delete';
    }
}
