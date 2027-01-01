<?php

declare(strict_types=1);

namespace Halogen\Doctor;

use JsonSerializable;

/** @internal */
final readonly class Finding implements JsonSerializable
{
    /**
     * @param  bool  $isBlocker  Whether the panel can't serve while it lasts, which the readiness route answers with a 503.
     * @param  bool  $isChoice  Whether the application's code states it on purpose, which counts as no problem.
     */
    public function __construct(public string $text, public bool $isBlocker = false, public bool $isChoice = false) {}

    public function jsonSerialize(): string
    {
        return $this->text;
    }
}
