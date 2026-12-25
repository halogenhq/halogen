<?php

declare(strict_types=1);

namespace Halogen\Schema;

/** @internal */
final readonly class ScreenWidgetData extends WireObject implements ScreenPartData
{
    protected const array TAGS = ['type' => 'widget'];

    public function __construct(public mixed $data) {}
}
