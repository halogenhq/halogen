<?php

declare(strict_types=1);

namespace Halogen\Action;

/** Creates a related record of the owner's in a modal, for the users whom the related policy's `create` allows. */
final class CreateAction extends BuiltinAction
{
    public function kind(): ActionKind
    {
        return ActionKind::Resource;
    }

    public function builtin(): string
    {
        return 'create';
    }
}
