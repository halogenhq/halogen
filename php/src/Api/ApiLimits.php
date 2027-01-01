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

    public const string OF_SEARCH = 'halogen.api.search';

    public const string OF_METADATA = 'halogen.programs.metadata';

    private const int PER_NETWORK = 600;

    /** The API and the MCP server count together, so the larger limit of the two holds for both. */
    public static function ofNetwork(Request $request): Limit
    {
        $programs = app(PanelDefinition::class)->programs;

        return Limit::perMinute(max(self::PER_NETWORK, $programs->api->rateLimit ?? 0, $programs->mcp->rateLimit ?? 0))->by((string) $request->ip());
    }

    public static function ofMetadata(Request $request): Limit
    {
        return Limit::perMinute(60)->by((string) $request->ip());
    }

    public static function ofSearch(Request $request): Limit
    {
        return Limit::perMinute(60)->by('search:'.self::user($request));
    }

    /** @return list<Limit> */
    public static function ofUser(Request $request): array
    {
        $api = app(PanelDefinition::class)->programs->api ?? Api::make();
        $user = self::user($request);
        $limits = [Limit::perMinute($api->rateLimit)->by("calls:{$user}")];

        return $request->isMethodSafe() ? $limits : [Limit::perMinute($api->writeRateLimit)->by("writes:{$user}"), ...$limits];
    }

    /** Whose tokens count together, so that a user gets no more calls by making more of them. */
    private static function user(Request $request): string
    {
        return app(PanelDefinition::class)->id.':'.serialize(ProgramEntry::of($request)->user->getAuthIdentifier());
    }
}
