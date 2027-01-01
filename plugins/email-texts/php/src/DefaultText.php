<?php

declare(strict_types=1);

namespace Halogen\EmailTexts;

/** An email's text as the code has it, with its tags as `{{ name }}`. */
final readonly class DefaultText
{
    /** @param string $body HTML. */
    public function __construct(public string $subject, public string $body) {}
}
