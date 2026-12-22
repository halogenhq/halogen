<?php

declare(strict_types=1);

namespace Halogen\Schema;

final readonly class OperandValue extends WireObject implements Operand
{
    public function __construct(public mixed $value) {}
}
