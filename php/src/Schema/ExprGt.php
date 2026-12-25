<?php

declare(strict_types=1);

namespace Halogen\Schema;

/** @internal */
final readonly class ExprGt extends Expression
{
    protected const array TAGS = ['op' => 'gt'];

    public function __construct(
        public string $field,
        public Operand $than,
    ) {}
}
