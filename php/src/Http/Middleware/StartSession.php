<?php

declare(strict_types=1);

namespace Halogen\Http\Middleware;

use Closure;
use Halogen\Http\SessionUse;
use Illuminate\Http\Request;
use Illuminate\Session\Middleware\StartSession as Middleware;
use Illuminate\Session\Store;
use Symfony\Component\HttpFoundation\Response;

/** @internal */
final class StartSession extends Middleware
{
    /** @param Store $session */
    protected function handleStatefulRequest(Request $request, $session, Closure $next): mixed
    {
        if (! SessionUse::isReadOnly($request)) {
            return parent::handleStatefulRequest($request, $session, $next);
        }

        $request->setLaravelSession($this->startSession($request, $session));
        $id = $session->getId();
        // What the last request flashed waits for a page that the user sees.
        $session->ageFlashData();
        /** @var Response $response */
        $response = $next($request);
        // The guard logged a remembered user in, and destroyed the session before it.
        if ($session->getId() !== $id) {
            $this->addCookieToResponse($response, $session);
            $session->save();
        }

        return $response;
    }
}
