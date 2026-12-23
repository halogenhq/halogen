<?php

declare(strict_types=1);

namespace Halogen\Eloquent;

use Illuminate\Contracts\Database\Query\Expression;
use Illuminate\Database\Grammar;

/**
 * SQL that `Dialect` builds of a quoted column, which isn't the literal that Laravel's own expression takes.
 *
 * @internal
 */
final readonly class Sql implements Expression
{
    public function __construct(private string $sql) {}

    public function getValue(Grammar $grammar): string
    {
        return $this->sql;
    }
}
