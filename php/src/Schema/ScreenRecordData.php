<?php

declare(strict_types=1);

namespace Halogen\Schema;

/** @internal */
final readonly class ScreenRecordData extends WireObject implements ScreenPartData
{
    protected const array TAGS = ['type' => 'record'];

    public function __construct(public RecordView $record) {}
}
