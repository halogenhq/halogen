<?php

declare(strict_types=1);

namespace Halogen\Schema;

/** @internal */
final readonly class ExprContains extends Expression
{
    protected const array TAGS = ['op' => 'contains'];

    public function __construct(
        public string $field,
        public string $value,
    ) {}
}
