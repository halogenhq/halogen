<?php

declare(strict_types=1);

namespace Halogen\Action;

/** Exports the selected records alone. */
final class ExportBulkAction extends BuiltinAction implements TransferAction
{
    /** @internal */
    public function kind(): ActionKind
    {
        return ActionKind::Bulk;
    }

    /** @internal */
    public function builtin(): string
    {
        return 'export';
    }
}
