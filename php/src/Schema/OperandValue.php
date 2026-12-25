<?php

declare(strict_types=1);

namespace Halogen\Schema;

/** @internal */
final readonly class OperandValue extends WireObject implements Operand
{
    public function __construct(public mixed $value) {}
}
