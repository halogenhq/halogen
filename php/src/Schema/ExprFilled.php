<?php

declare(strict_types=1);

namespace Halogen\Schema;

final readonly class ExprFilled extends WireObject implements Expr
{
    protected const array TAGS = ['op' => 'filled'];

    public function __construct(public string $field) {}
}
