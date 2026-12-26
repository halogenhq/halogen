<?php

declare(strict_types=1);

namespace Halogen\Schema;

/** @internal */
final readonly class ColumnLayoutSplit extends WireObject implements ColumnLayout
{
    protected const array TAGS = ['type' => 'split'];

    /** @param  list<ColumnLayout>  $components */
    public function __construct(
        public array $components,
        public ContainerSize|Absent $from = Absent::Property,
    ) {}
}
