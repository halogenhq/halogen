<?php

declare(strict_types=1);

namespace Halogen\Schema;

/** @internal */
final readonly class GlobalSearchResultAction extends WireObject
{
    public function __construct(
        public string $label,
        public string $name,
        public string $url,
        public bool|Absent $openUrlInNewTab = Absent::Property,
    ) {}
}
