<?php

declare(strict_types=1);

namespace Halogen\Schema;

final readonly class ExprLte extends WireObject implements Expr
{
    protected const array TAGS = ['op' => 'lte'];

    public function __construct(
        public string $field,
        public Operand $than,
    ) {}
}
