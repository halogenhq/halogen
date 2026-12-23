<?php

declare(strict_types=1);

namespace Halogen\Ai\OAuth;

use Illuminate\Cache\RateLimiting\Limit;
use Illuminate\Http\Exceptions\ThrottleRequestsException;
use Illuminate\Http\Request;
use Illuminate\Support\Facades\RateLimiter;

/** @internal */
final class OAuthLimits
{
    public const string OF_TOKENS = 'halogen.oauth.tokens';

    public const string OF_REGISTRATIONS = 'halogen.oauth.registrations';

    private const int PER_MINUTE = 60;

    public static function ofTokens(Request $request): Limit
    {
        return Limit::perMinute(self::PER_MINUTE)->by((string) $request->ip());
    }

    public static function ofRegistrations(Request $request): Limit
    {
        return Limit::perMinute(10)->by((string) $request->ip());
    }

    /** Counted for a refresh token that stands, so that nobody else spends a user's budget with the client's public ID. */
    public static function hit(Token $token): void
    {
        $key = 'halogen.oauth.refresh:'.hash('sha256', serialize([$token->panel, $token->oauth_client_id, $token->user_type, $token->user_id]));
        if (! RateLimiter::attempt($key, self::PER_MINUTE, static fn (): bool => true)) {
            throw new ThrottleRequestsException('Too Many Attempts.', headers: ['Retry-After' => RateLimiter::availableIn($key), 'Cache-Control' => 'no-store']);
        }
    }
}
