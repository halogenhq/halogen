<?php

declare(strict_types=1);

namespace Halogen\Http;

use Halogen\Events\AuthorizationDenied;
use Halogen\Notification;
use Halogen\PanelDefinition;
use Halogen\Schema\PageComponent;
use Halogen\Schema\PageError;
use Halogen\Schema\Status;
use Illuminate\Auth\Access\AuthorizationException;
use Illuminate\Http\Request;
use Illuminate\Support\Facades\Auth;
use Inertia\Inertia;
use Inertia\Support\Header;
use Symfony\Component\HttpFoundation\Response;
use Throwable;

/**
 * How the panel answers what Laravel's handler rendered of an exception: a visit gets the error page in the panel's
 * shell, and a write goes back with a toast, so that the page keeps what the user typed.
 *
 * @internal
 */
final readonly class Failure
{
    public function __construct(private PanelDefinition $panel) {}

    public function answer(Request $request, Response $response): Response
    {
        $exception = $response->exception ?? null;
        $status = $response->getStatusCode();
        if (! $exception instanceof Throwable || $status < 400) {
            return $response;
        }
        $isDenied = $exception instanceof AuthorizationException || $status === Response::HTTP_FORBIDDEN;
        if ($isDenied && ! $response->headers->has('X-CSRF-Error')) {
            event(AuthorizationDenied::of($this->panel, Auth::user(), $request));
        }
        // Laravel's page of an error, with its trace.
        $isDebugged = $status >= 500 && config()->boolean('app.debug');
        if ($status === Response::HTTP_UNPROCESSABLE_ENTITY || $request->expectsJson() || $isDebugged) {
            return $response;
        }
        if ($request->hasHeader(Header::INERTIA) && ! $request->isMethodSafe()) {
            return $this->toast($status, $exception, $response->headers->get('Retry-After'));
        }

        $page = Inertia::render(PageComponent::Error->value, ['error' => new PageError($this->message($status, $exception), $status)])
            ->toResponse($request);
        $page->setStatusCode($status);
        foreach (['X-CSRF-Error', 'Retry-After', 'Allow'] as $header) {
            if ($response->headers->has($header)) {
                $page->headers->set($header, $response->headers->get($header));
            }
        }

        return $page;
    }

    private function toast(int $status, Throwable $exception, ?string $retryAfter): Response
    {
        $catalog = Catalog::current();
        $title = match (true) {
            $status === Response::HTTP_NOT_FOUND => $catalog->message('resources.missing'),
            $status === Response::HTTP_TOO_MANY_REQUESTS => $catalog->message('actions.throttled.title'),
            $status >= 500 => $catalog->message('resources.failed'),
            default => $this->message($status, $exception),
        };
        $toast = Notification::make($title)->status(Status::Danger);
        if ($status === Response::HTTP_TOO_MANY_REQUESTS && $retryAfter !== null) {
            $toast->body($catalog->message('actions.throttled.body', ['seconds' => $retryAfter]));
        }
        $toast->send();

        return redirect()->back(fallback: $this->panel->url());
    }

    // Only what a policy or the panel writes for the user. Laravel's message of a missing record names its model.
    private function message(int $status, Throwable $exception): string
    {
        $isWritten = in_array($status, [Response::HTTP_FORBIDDEN, Response::HTTP_CONFLICT, Response::HTTP_GONE], true);

        return ($isWritten ? $exception->getMessage() : '') ?: Response::$statusTexts[$status] ?? 'Error';
    }
}
