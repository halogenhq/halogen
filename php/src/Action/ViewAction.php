<?php

declare(strict_types=1);

namespace Halogen\Action;

/** Goes to a record's View page, for the users whom the policy's `view` allows. */
final class ViewAction extends BuiltinAction
{
    public private(set) bool $isInModal = false;

    /** Opens the record in a modal over the page rather than going to its own. */
    public function inModal(): self
    {
        $this->isInModal = true;

        return $this;
    }

    /** @internal */
    public function builtin(): string
    {
        return 'view';
    }
}
