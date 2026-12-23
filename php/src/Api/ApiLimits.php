<?php

declare(strict_types=1);

namespace Halogen\Api;

use Halogen\Ai\ProgramEntry;
use Halogen\PanelDefinition;
use Illuminate\Cache\RateLimiting\Limit;
use Illuminate\Http\Request;

/**
 * How many calls of the API a network sends, before anyone looks for its token, and how many a user's tokens do.
 *
 * @internal
 */
final class ApiLimits
{
    public const string OF_NETWORK = 'halogen.programs.network';

    public const string OF_USER = 'halogen.api.user';

    public const string OF_METADATA = 'halogen.programs.metadata';

    private const int PER_NETWORK = 600;

    public static function ofNetwork(Request $request): Limit
    {
        return Limit::perMinute(self::PER_NETWORK)->by((string) $request->ip());
    }

    public static function ofMetadata(Request $request): Limit
    {
        return Limit::perMinute(60)->by((string) $request->ip());
    }

    /** @return list<Limit> */
    public static function ofUser(Request $request): array
    {
        $panel = app(PanelDefinition::class);
        $api = $panel->programs->api ?? Api::make();
        // Together, so that a user gets no more calls by making more tokens.
        $user = "{$panel->id}:".serialize(ProgramEntry::of($request)->user->getAuthIdentifier());
        $limits = [Limit::perMinute($api->rateLimit)->by("calls:{$user}")];

        return $request->isMethodSafe() ? $limits : [Limit::perMinute($api->writeRateLimit)->by("writes:{$user}"), ...$limits];
    }
}
