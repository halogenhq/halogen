<?php

declare(strict_types=1);

namespace Halogen\Action;

/** Opens the dialog of the list's export, which runs from there. */
final class ExportAction extends BuiltinAction implements TransferAction
{
    /** @internal */
    public function kind(): ActionKind
    {
        return ActionKind::Resource;
    }

    /** @internal */
    public function builtin(): string
    {
        return 'export';
    }
}
