<?php

declare(strict_types=1);

namespace Halogen\Table;

use Closure;

/**
 * A value that PHP computes of a record, under a name that no column of the model has.
 *
 * @internal
 */
final readonly class Computed
{
    public function __construct(private string $name, public Closure $state) {}

    public function name(): string
    {
        return $this->name;
    }
}
