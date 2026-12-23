<?php

declare(strict_types=1);

namespace Halogen;

use LogicException;

final class InvalidDeclarations extends LogicException
{
    /**
     * @param  non-empty-list<string>  $problems
     * @param  list<string>  $missing  Those of a table or a column that the database lacks.
     */
    public function __construct(public readonly array $problems, public readonly array $missing = [])
    {
        parent::__construct("The panel can't boot:\n- ".implode("\n- ", $problems));
    }
}
