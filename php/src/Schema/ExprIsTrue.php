<?php

declare(strict_types=1);

namespace Halogen\Schema;

/** @internal */
final readonly class ExprIsTrue extends Expression
{
    protected const array TAGS = ['op' => 'isTrue'];

    public function __construct(public string $field) {}
}
