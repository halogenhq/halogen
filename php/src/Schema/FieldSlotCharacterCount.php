<?php

declare(strict_types=1);

namespace Halogen\Schema;

/** @internal */
final readonly class FieldSlotCharacterCount extends WireObject implements FieldSlot
{
    protected const array TAGS = ['type' => 'characterCount'];
}
