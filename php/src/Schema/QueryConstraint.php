<?php

declare(strict_types=1);

namespace Halogen\Schema;

/** @internal */
final readonly class QueryConstraint extends WireObject
{
    /**
     * @param  list<QueryOperator>  $operators
     * @param  list<SelectOption>|Absent  $options
     */
    public function __construct(
        public QueryConstraintKind $kind,
        public string $label,
        public string $name,
        public array $operators,
        public array|Absent $options = Absent::Property,
    ) {}
}
