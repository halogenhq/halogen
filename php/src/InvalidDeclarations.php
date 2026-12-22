<?php

declare(strict_types=1);

namespace Halogen;

use LogicException;

final class InvalidDeclarations extends LogicException
{
    /** @param non-empty-list<string> $problems */
    public function __construct(public readonly array $problems)
    {
        parent::__construct("The panel can't boot:\n- ".implode("\n- ", $problems));
    }
}
