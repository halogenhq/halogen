<?php

declare(strict_types=1);

namespace Halogen\Ai;

use SensitiveParameter;

/** A token as it's created. Nothing shows its plain text again. */
final readonly class NewAccessToken
{
    public function __construct(#[SensitiveParameter] public string $plainText, public AccessToken $token) {}

    /** @return array<string, mixed> */
    public function __debugInfo(): array
    {
        return ['token' => $this->token];
    }
}
