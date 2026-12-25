<?php

declare(strict_types=1);

namespace Halogen\Schema;

/** @internal */
final readonly class AiGrantSummary extends WireObject
{
    /**
     * @param  list<string>|Absent  $resources
     * @param  list<string>  $scopes
     * @param  list<string>|Absent  $tenants
     */
    public function __construct(
        public array $scopes,
        public array|Absent $resources = Absent::Property,
        public array|Absent $tenants = Absent::Property,
    ) {}
}
