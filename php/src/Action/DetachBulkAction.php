<?php

declare(strict_types=1);

namespace Halogen\Action;

/** Removes the selected records' rows of the join table, once the user confirms. */
final class DetachBulkAction extends BuiltinAction
{
    /** @internal */
    public function kind(): ActionKind
    {
        return ActionKind::Bulk;
    }

    /** @internal */
    public function builtin(): string
    {
        return 'detach';
    }
}
