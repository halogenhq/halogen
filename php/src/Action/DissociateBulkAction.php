<?php

declare(strict_types=1);

namespace Halogen\Action;

/** Empties the selected records' foreign key, once the user confirms. */
final class DissociateBulkAction extends BuiltinAction
{
    /** @internal */
    public function kind(): ActionKind
    {
        return ActionKind::Bulk;
    }

    /** @internal */
    public function builtin(): string
    {
        return 'dissociate';
    }
}
