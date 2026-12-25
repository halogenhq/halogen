<?php

declare(strict_types=1);

namespace Halogen\Schema;

/** @internal */
final readonly class QueryBuilderProps extends WireObject
{
    /** @param  list<QueryConstraint>  $constraints */
    public function __construct(
        public array $constraints,
        public int $maxDepth,
        public int $maxRules,
    ) {}
}
