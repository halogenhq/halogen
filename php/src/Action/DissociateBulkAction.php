<?php

declare(strict_types=1);

namespace Halogen\Action;

/** Empties the selected records' foreign key, once the user confirms. */
final class DissociateBulkAction extends BuiltinAction
{
    public function kind(): ActionKind
    {
        return ActionKind::Bulk;
    }

    public function builtin(): string
    {
        return 'dissociate';
    }
}
