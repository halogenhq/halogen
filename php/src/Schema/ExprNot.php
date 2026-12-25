<?php

declare(strict_types=1);

namespace Halogen\Schema;

/** @internal */
final readonly class ExprNot extends Expression
{
    protected const array TAGS = ['op' => 'not'];

    public function __construct(public Expr $expr) {}
}
