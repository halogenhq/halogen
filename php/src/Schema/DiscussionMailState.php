<?php

declare(strict_types=1);

namespace Halogen\Schema;

/** @internal */
final readonly class DiscussionMailState extends WireObject
{
    public function __construct(
        public bool $enabled,
        public string $url,
    ) {}
}
