<?php

declare(strict_types=1);

namespace Halogen\Schema;

/** @internal */
final readonly class ExprStartsWith extends Expression
{
    protected const array TAGS = ['op' => 'startsWith'];

    public function __construct(
        public string $field,
        public string $value,
    ) {}
}
