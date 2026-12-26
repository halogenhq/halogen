<?php

declare(strict_types=1);

namespace Halogen\Schema;

/** @internal */
final readonly class AppAuthenticationState extends WireObject
{
    public function __construct(
        public bool $canRegenerateRecoveryCodes,
        public int $codeLength,
        public bool $isEnabled,
        public bool $isRecoverable,
        public int $recoveryCodesRemaining,
    ) {}
}
