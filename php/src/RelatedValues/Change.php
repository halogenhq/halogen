<?php

declare(strict_types=1);

namespace Halogen\RelatedValues;

/** What a save changed of a related value, in words that a reader of the activity log knows. */
final readonly class Change
{
    public function __construct(public mixed $old, public mixed $new) {}
}
