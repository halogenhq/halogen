<?php

declare(strict_types=1);

namespace Halogen\Schema;

/** @internal */
final readonly class AssetModule extends WireObject
{
    /**
     * @param  list<string>|Absent  $components
     * @param  list<string>|Absent  $pages
     * @param  list<string>|Absent  $stylesheets
     */
    public function __construct(
        public string $url,
        public array|Absent $components = Absent::Property,
        public array|Absent $pages = Absent::Property,
        public array|Absent $stylesheets = Absent::Property,
    ) {}
}
