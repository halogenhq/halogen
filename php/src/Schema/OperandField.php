<?php

declare(strict_types=1);

namespace Halogen\Schema;

final readonly class OperandField extends WireObject implements Operand
{
    public function __construct(public string $field) {}
}
