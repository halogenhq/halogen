<?php

declare(strict_types=1);

namespace Halogen\Widgets;

/** The figure of one group of a partition. */
final readonly class PartitionValue
{
    public function __construct(public string $label, public int|float $value) {}
}
