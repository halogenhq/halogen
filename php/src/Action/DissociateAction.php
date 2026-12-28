<?php

declare(strict_types=1);

namespace Halogen\Action;

/** Empties a record's foreign key, once the user confirms, where the related policy's `update` allows it. */
final class DissociateAction extends BuiltinAction
{
    /** @internal */
    public function builtin(): string
    {
        return 'dissociate';
    }
}
