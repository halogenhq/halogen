<?php

declare(strict_types=1);

namespace Halogen\Tests\Fixtures\Vault;

use Halogen\Accounts\MultiFactorAuthenticationProvider;
use Halogen\Accounts\MultiFactorChallenge;
use Illuminate\Contracts\Auth\Authenticatable;

final class Riddle implements MultiFactorAuthenticationProvider
{
    public function id(): string
    {
        return 'riddle';
    }

    public function label(): string
    {
        return 'Riddle';
    }

    public function isEnabled(Authenticatable $user): bool
    {
        return $user instanceof Keeper && $user->getAttribute('riddle') !== null;
    }

    public function codeLength(): int
    {
        return 4;
    }

    public function sendCode(MultiFactorChallenge $challenge): bool
    {
        return false;
    }

    public function verify(MultiFactorChallenge $challenge, string $answer): bool
    {
        return $challenge->user instanceof Keeper && $challenge->user->getAttribute('riddle') === $answer;
    }

    public function actions(): array
    {
        return [LearnRiddle::class];
    }
}
