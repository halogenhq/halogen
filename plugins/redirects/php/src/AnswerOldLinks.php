<?php

declare(strict_types=1);

namespace Halogen\Redirects;

use Closure;
use Illuminate\Http\RedirectResponse;
use Illuminate\Http\Request;
use Symfony\Component\HttpFoundation\Response;

/**
 * Answers an address that the website has no page at with its redirect, and keeps the others for the Missing pages. A page of
 * the website always wins, since it looks only after a 404.
 *
 * Append it to the application's global middleware in `bootstrap/app.php`.
 */
final readonly class AnswerOldLinks
{
    public function __construct(private Website $website, private Leads $leads, private MissedVisits $missed) {}

    /** @param Closure(Request): Response $next */
    public function handle(Request $request, Closure $next): Response
    {
        $request->attributes->set(self::class, true);
        $response = $next($request);
        if ($response->getStatusCode() !== Response::HTTP_NOT_FOUND || ! in_array($request->getMethod(), ['GET', 'HEAD'], true)) {
            return $response;
        }
        $path = Address::pathOf($request->getPathInfo());
        if ($this->website->isPanel($request->getHost(), $path)) {
            return $response;
        }

        // A failed query leaves the visitor the website's own 404.
        return rescue(fn (): ?Response => $this->answer($request, $path)) ?? $response;
    }

    /** @internal Whether the request came through it, as each does once the application appends it. */
    public static function isInstalled(Request $request): bool
    {
        return $request->attributes->has(self::class);
    }

    private function answer(Request $request, string $path): ?Response
    {
        $lead = $this->leads->of($path);
        if ($lead->redirect === null || $lead->address === null) {
            $this->missed->keep($request, $path);

            return null;
        }
        // Without Eloquent, which would date the row: its `updated_at` is the version of a form that an editor has open.
        rescue(fn () => Redirect::query()->toBase()->where('id', $lead->redirect->id)->increment('hits', 1, ['last_hit_at' => now()]));

        // A browser that kept a 301 would never see the address take its page back.
        return new RedirectResponse(Address::location($lead->address, $request->server->getString('QUERY_STRING')), $lead->redirect->status->code(), ['Cache-Control' => 'no-cache']);
    }
}
