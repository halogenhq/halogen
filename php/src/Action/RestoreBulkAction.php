<?php

declare(strict_types=1);

namespace Halogen\Action;

/** Takes the selected records that the policy's `restore` allows out of the trash. */
final class RestoreBulkAction extends BuiltinAction
{
    public function kind(): ActionKind
    {
        return ActionKind::Bulk;
    }

    public function builtin(): string
    {
        return 'restore';
    }
}
