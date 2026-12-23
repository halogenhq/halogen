<?php

declare(strict_types=1);

namespace Halogen\Http\Controllers;

use Halogen\Accounts\AccountThrottle;
use Halogen\Security\CspReports;
use Illuminate\Cache\RateLimiting\Limit;
use Illuminate\Http\Request;
use Illuminate\Http\Response;
use Illuminate\Support\Facades\Log;

/**
 * Logs what the browsers refused of the panel's policy. They send the reports with neither the page's cookies nor its
 * CSRF token, so anyone may, and the route is outside the session.
 *
 * @internal
 */
final class CspReportController
{
    public const string LIMITER = 'halogen-csp-reports';

    private const int PER_MINUTE = 60;

    private const int MAX_BYTES = 64 * 1024;

    private const int MAX_LOGGED = 20;

    public static function limit(Request $request): Limit
    {
        return Limit::perMinute(self::PER_MINUTE)->by(AccountThrottle::network($request));
    }

    public function __invoke(Request $request): Response
    {
        $body = $request->getContent();
        abort_if(strlen($body) > self::MAX_BYTES, 413);
        $violations = CspReports::read($body);
        abort_if($violations === null, 400);
        foreach (array_slice($violations, 0, self::MAX_LOGGED) as $violation) {
            Log::warning('The panel\'s Content Security Policy was violated.', $violation);
        }

        return response()->noContent();
    }
}
