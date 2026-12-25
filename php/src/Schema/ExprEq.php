<?php

declare(strict_types=1);

namespace Halogen\Schema;

/** @internal */
final readonly class ExprEq extends Expression
{
    protected const array TAGS = ['op' => 'eq'];

    public function __construct(
        public string $field,
        public mixed $value,
    ) {}
}
