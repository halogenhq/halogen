<?php

declare(strict_types=1);

namespace Halogen\Schema;

/** @internal */
final readonly class ExprFilled extends Expression
{
    protected const array TAGS = ['op' => 'filled'];

    public function __construct(public string $field) {}
}
