<?php

declare(strict_types=1);

namespace Halogen\EmailTexts;

/**
 * A subject with its tags as `{{ name }}`, and a body as the rich editor stores it.
 *
 * @internal
 */
final readonly class Wording
{
    public function __construct(public string $subject, public string $body) {}
}
