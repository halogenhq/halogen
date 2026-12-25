<?php

declare(strict_types=1);

namespace Halogen\Schema;

/** @internal */
final readonly class IconOptions extends WireObject
{
    /**
     * @param  Map<list<IconElement>>  $iconNodes
     * @param  list<CustomIcon|Icon>  $icons
     */
    public function __construct(
        public Map $iconNodes,
        public array $icons,
        public int $total,
    ) {}
}
