<?php

declare(strict_types=1);

namespace Halogen\Accounts;

use InvalidArgumentException;

/** A code of six digits by email, which the {@see EmailAuthenticationCode} notification sends. */
final class EmailAuthentication
{
    /** @internal */
    public private(set) int $codeExpiry = 240;

    private function __construct() {}

    public static function make(): self
    {
        return new self;
    }

    /** For how long a code works. Four minutes, unless set. */
    public function codeExpiry(int $seconds): self
    {
        $this->codeExpiry = $seconds > 0 ? $seconds : throw new InvalidArgumentException("An emailed code can't expire after {$seconds} seconds: give it one or more.");

        return $this;
    }
}
