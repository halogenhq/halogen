<?php

declare(strict_types=1);

namespace Halogen\Schema;

final readonly class DiscussionChanged extends WireObject
{
    public function __construct(public string $message) {}
}
