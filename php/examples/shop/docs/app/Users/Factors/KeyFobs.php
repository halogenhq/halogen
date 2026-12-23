<?php

declare(strict_types=1);

namespace Docs\Users\Factors;

// #region users-and-access/mfa/custom-provider
use App\Models\User;
use Halogen\Accounts\MultiFactorAuthenticationProvider;
use Halogen\Accounts\MultiFactorChallenge;
use Illuminate\Contracts\Auth\Authenticatable;
use Illuminate\Support\Facades\Http;
use SensitiveParameter;

final class KeyFobs implements MultiFactorAuthenticationProvider
{
    public function id(): string
    {
        return 'key-fob';
    }

    public function label(): string
    {
        return 'Key fob';
    }

    public function isEnabled(Authenticatable $user): bool
    {
        return $user instanceof User && $user->key_fob_serial !== null;
    }

    public function codeLength(): int
    {
        return 6;
    }

    public function sendCode(MultiFactorChallenge $challenge): bool
    {
        return false;
    }

    public function verify(MultiFactorChallenge $challenge, #[SensitiveParameter] string $answer): bool
    {
        return $challenge->user instanceof User && Http::asForm()
            ->post('https://fobs.example.com/verify', ['user' => $challenge->user->email, 'code' => $answer])
            ->successful();
    }

    public function actions(): array
    {
        return [ReportLostFob::class];
    }
}
// #endregion users-and-access/mfa/custom-provider
