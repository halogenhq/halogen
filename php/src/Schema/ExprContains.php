<?php

declare(strict_types=1);

namespace Halogen\Schema;

final readonly class ExprContains extends WireObject implements Expr
{
    protected const array TAGS = ['op' => 'contains'];

    public function __construct(
        public string $field,
        public string $value,
    ) {}
}
