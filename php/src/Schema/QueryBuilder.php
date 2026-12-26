<?php

declare(strict_types=1);

namespace Halogen\Schema;

/** @internal */
final readonly class QueryBuilder extends WireObject implements BuiltinFilter
{
    protected const array TAGS = ['component' => 'QueryBuilder'];

    protected const array SPREADS = ['filterBase', 'queryBuilderProps'];

    public function __construct(
        public FilterBase $filterBase,
        public QueryBuilderProps $queryBuilderProps,
    ) {}
}
