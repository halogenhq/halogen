<?php

declare(strict_types=1);

namespace Halogen\Accounts;

use InvalidArgumentException;

/** The six digits that an authenticator app shows, which change every 30 seconds. */
final class AppAuthentication
{
    /** @internal */
    public private(set) ?string $brandName = null;

    /** @internal */
    public private(set) bool $isRecoverable = false;

    /** @internal */
    public private(set) int $recoveryCodeCount = 8;

    /** @internal */
    public private(set) bool $regeneratesRecoveryCodes = true;

    private function __construct() {}

    public static function make(): self
    {
        return new self;
    }

    /** What the app names the account after. The panel's brand name, unless set. */
    public function brandName(string $name): self
    {
        $this->brandName = $name;

        return $this;
    }

    /** Gives the user codes, once, that each log them in a single time without their app. */
    public function recoverable(): self
    {
        $this->isRecoverable = true;

        return $this;
    }

    /** How many recovery codes a user gets. Eight, unless set. */
    public function recoveryCodeCount(int $count): self
    {
        $this->recoveryCodeCount = $count > 0 ? $count : throw new InvalidArgumentException('A user gets at least one recovery code.');

        return $this;
    }

    public function withoutRecoveryCodeRegeneration(): self
    {
        $this->regeneratesRecoveryCodes = false;

        return $this;
    }
}
