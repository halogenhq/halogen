<?php

declare(strict_types=1);

namespace Halogen\Http;

use Halogen\PanelDefinition;
use Illuminate\Cache\RateLimiting\Limit;
use Illuminate\Http\Request;

/**
 * What a form asks as the user fills it in: a live validation, and what a live field changes. The two share one budget.
 *
 * @internal
 */
final class LiveRequests
{
    public const string LIMITER = 'halogen-live';

    private const int PER_MINUTE = 60;

    public static function isLive(Request $request): bool
    {
        return $request->isAttemptingPrecognition() || $request->routeIs('halogen.*.form-state');
    }

    public static function limit(Request $request): Limit
    {
        $id = $request->user()?->getAuthIdentifier();
        $by = is_scalar($id) ? "user:{$id}" : "guest:{$request->ip()}";

        return self::isLive($request) ? Limit::perMinute(self::PER_MINUTE)->by(app(PanelDefinition::class)->id.":{$by}") : Limit::none();
    }
}
