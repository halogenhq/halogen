<?php

declare(strict_types=1);

namespace Halogen\Http\Middleware;

use Closure;
use Halogen\Http\SessionUse;
use Halogen\Http\TabAnswers;
use Halogen\PanelDefinition;
use Illuminate\Contracts\Cache\Factory;
use Illuminate\Contracts\Cache\LockTimeoutException;
use Illuminate\Contracts\Session\Session;
use Illuminate\Http\Request;
use Illuminate\Routing\Route;
use Illuminate\Session\Middleware\StartSession as Middleware;
use Illuminate\Session\SessionManager;
use Illuminate\Session\Store;
use Symfony\Component\HttpFoundation\Response;

/** @internal */
final class StartSession extends Middleware
{
    private const int RETRY_AFTER = 1;

    public function __construct(SessionManager $manager, Factory $cache)
    {
        parent::__construct($manager, static fn (): Factory => $cache);
    }

    /**
     * Has the writes and the visits of one session wait for each other, as Laravel's `block()` does on a route, since each
     * writes back the whole of what it read. A request that only reads the session waits for none.
     *
     * @param  Request  $request
     */
    public function handle($request, Closure $next): mixed
    {
        $lock = app(PanelDefinition::class)->security->sessionLock;
        $route = $request->route();
        // The `cookie` driver keeps the session in the browser, where no lock helps.
        $isLocked = $lock !== null && ! SessionUse::isReadOnly($request) && $this->manager->getDefaultDriver() !== 'cookie';
        if ($route instanceof Route) {
            $isLocked ? $route->block($lock->seconds, $lock->wait) : $route->withoutBlocking();
        }
        try {
            return $isLocked ? parent::handle($request, $next) : $this->handleStatefulRequest($request, $this->getSession($request), $next);
        } catch (LockTimeoutException) {
            // Refused before the session is read, so nothing of the panel's answers it.
            return new Response('Another request of this session is running.', Response::HTTP_LOCKED, ['Retry-After' => self::RETRY_AFTER]);
        }
    }

    /** @param Session $session */
    protected function handleStatefulRequest(Request $request, $session, Closure $next): mixed
    {
        if (! SessionUse::isReadOnly($request)) {
            return parent::handleStatefulRequest($request, $session, $session instanceof Store ? self::answerTab($session, $next) : $next);
        }

        $request->setLaravelSession($this->startSession($request, $session));
        $id = $session->getId();
        // What the last request flashed waits for a page that the user sees.
        if ($session instanceof Store) {
            $session->ageFlashData();
        }
        /** @var Response $response */
        $response = $next($request);
        // The guard logged a remembered user in, and destroyed the session before it, or the application's own wrote to it.
        if ($session->getId() !== $id || $request->attributes->getBoolean(AuthenticateSession::class)) {
            $this->addCookieToResponse($response, $session);
            $session->save();
        }

        return $response;
    }

    private static function answerTab(Store $session, Closure $next): Closure
    {
        return static function (Request $request) use ($session, $next): Response {
            TabAnswers::take($request, $session);
            /** @var Response $response */
            $response = $next($request);
            TabAnswers::leave($request, $session, $response);

            return $response;
        };
    }
}
