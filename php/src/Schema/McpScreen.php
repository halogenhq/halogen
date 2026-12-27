<?php

declare(strict_types=1);

namespace Halogen\Schema;

/** @internal */
final readonly class McpScreen extends WireObject
{
    /** @param  Map<ScreenPartData>  $data */
    public function __construct(
        public Map $data,
        public McpScreenPanel $panel,
        public string $readAt,
        public ScreenView $screen,
        public string $v,
    ) {}
}
