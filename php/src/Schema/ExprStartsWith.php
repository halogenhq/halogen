<?php

declare(strict_types=1);

namespace Halogen\Schema;

final readonly class ExprStartsWith extends WireObject implements Expr
{
    protected const array TAGS = ['op' => 'startsWith'];

    public function __construct(
        public string $field,
        public string $value,
    ) {}
}
