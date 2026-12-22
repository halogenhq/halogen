<?php

declare(strict_types=1);

namespace Halogen\Schema;

final readonly class ExprNot extends WireObject implements Expr
{
    protected const array TAGS = ['op' => 'not'];

    public function __construct(public Expr $expr) {}
}
