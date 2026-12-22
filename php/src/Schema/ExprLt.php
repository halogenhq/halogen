<?php

declare(strict_types=1);

namespace Halogen\Schema;

final readonly class ExprLt extends WireObject implements Expr
{
    protected const array TAGS = ['op' => 'lt'];

    public function __construct(
        public string $field,
        public Operand $than,
    ) {}
}
