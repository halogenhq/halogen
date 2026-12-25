<?php

declare(strict_types=1);

namespace Halogen\Schema;

/** @internal */
final readonly class ScreenTableData extends WireObject implements ScreenPartData
{
    protected const array TAGS = ['type' => 'table'];

    public function __construct(public TableWidgetData $table) {}
}
