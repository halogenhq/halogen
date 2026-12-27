<?php

declare(strict_types=1);

namespace Halogen\Schema;

/** @internal */
final readonly class McpScreenPanel extends WireObject
{
    public function __construct(
        public string $brandName,
        public string $formattingLocale,
        public string $locale,
        public string $timezone,
        public string $url,
    ) {}
}
