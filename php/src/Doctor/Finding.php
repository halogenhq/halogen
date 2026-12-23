<?php

declare(strict_types=1);

namespace Halogen\Doctor;

use JsonSerializable;

/** @internal */
final readonly class Finding implements JsonSerializable
{
    /** @param bool $isBlocker Whether the panel can't serve while it lasts, which the readiness route answers with a 503. */
    public function __construct(public string $text, public bool $isBlocker = false) {}

    public function jsonSerialize(): string
    {
        return $this->text;
    }
}
