<?php

declare(strict_types=1);

namespace Halogen\Widgets;

/** The figure of one group of a partition. */
final readonly class PartitionValue
{
    /** @param ListUrl<*>|null $url The records behind it. */
    public function __construct(public string $label, public int|float $value, public ?ListUrl $url = null) {}
}
