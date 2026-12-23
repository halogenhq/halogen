<?php

declare(strict_types=1);

namespace Halogen\Http\Middleware;

use Closure;
use Halogen\Http\Catalog;
use Halogen\Http\SessionUse;
use Halogen\Notification;
use Halogen\PanelDefinition;
use Halogen\Schema\Status;
use Illuminate\Foundation\Http\Middleware\PreventRequestForgery as Middleware;
use Illuminate\Session\TokenMismatchException;
use Inertia\Support\Header;
use Symfony\Component\HttpKernel\Exception\HttpException;

/** @internal */
final class PreventRequestForgery extends Middleware
{
    public function handle($request, Closure $next): mixed
    {
        try {
            return parent::handle($request, $next);
        } catch (TokenMismatchException $mismatch) {
            if ($request->hasHeader(Header::INERTIA) && ! $request->isAttemptingPrecognition()) {
                Notification::make(Catalog::current()->message('errors.expired'))->status(Status::Danger)->send();

                return redirect()->back(fallback: $this->app->make(PanelDefinition::class)->url());
            }

            throw new HttpException(403, $mismatch->getMessage(), $mismatch, ['X-CSRF-Error' => 'token-mismatch']);
        }
    }

    // One that lands after a login would put back the token of the session before it.
    protected function addCookieToResponse($request, $response): mixed
    {
        return SessionUse::isReadOnly($request) ? $response : parent::addCookieToResponse($request, $response);
    }
}
