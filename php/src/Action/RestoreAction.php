<?php

declare(strict_types=1);

namespace Halogen\Action;

/** Takes a record out of the trash, where the policy's `restore` allows it. It shows on the deleted records alone. */
final class RestoreAction extends BuiltinAction
{
    public function builtin(): string
    {
        return 'restore';
    }
}
