<?php

declare(strict_types=1);

namespace Halogen\Schema;

/** @internal */
final readonly class DashboardLayoutWrite extends WireObject
{
    /**
     * @param  list<string>  $hidden
     * @param  list<DashboardLayoutWidget>  $widgets
     */
    public function __construct(
        public array $hidden,
        public array $widgets,
    ) {}
}
