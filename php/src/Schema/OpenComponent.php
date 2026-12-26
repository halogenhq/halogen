<?php

declare(strict_types=1);

namespace Halogen\Schema;

/** @internal */
final readonly class OpenComponent extends WireObject implements Component
{
    protected const array SPREADS = ['extra'];

    /** @param  Map<mixed>  $extra */
    public function __construct(
        public string $component,
        public Map $extra = new Map,
    ) {}
}
