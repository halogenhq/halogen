<?php

declare(strict_types=1);

namespace Halogen\Schema;

/** @internal */
final readonly class RenderHookComponent extends WireObject
{
    /**
     * @param  list<PageComponent>|Absent  $pages
     * @param  list<string>|Absent  $resources
     */
    public function __construct(
        public string $component,
        public RenderHook $hook,
        public mixed $props,
        public array|Absent $pages = Absent::Property,
        public string|Absent $propsKey = Absent::Property,
        public array|Absent $resources = Absent::Property,
    ) {}
}
