<?php

declare(strict_types=1);

namespace Halogen\Schema;

/** @internal */
final readonly class ChartFilter extends WireObject
{
    /** @param  list<ChartFilterOption>  $options */
    public function __construct(
        public array $options,
        public string $value,
    ) {}
}
