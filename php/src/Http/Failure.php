<?php

declare(strict_types=1);

namespace Halogen\Http;

use Halogen\Accounts\PasswordConfirmation;
use Halogen\Accounts\PasswordConfirmationRequired;
use Halogen\Authorization\AbilityNames;
use Halogen\Events\AuthorizationDenied;
use Halogen\I18n\Words;
use Halogen\Notification;
use Halogen\PanelDefinition;
use Halogen\Schema\Absent;
use Halogen\Schema\ErrorDenial;
use Halogen\Schema\PageComponent;
use Halogen\Schema\PageError;
use Halogen\Schema\Status;
use Halogen\Support\Dispatch;
use Illuminate\Auth\Access\AuthorizationException;
use Illuminate\Http\Exceptions\ThrottleRequestsException;
use Illuminate\Http\JsonResponse;
use Illuminate\Http\Request;
use Illuminate\Support\Facades\Auth;
use Illuminate\Validation\ValidationException;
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
    // Any other refusal says something of the record that the page shows, which stays open under its toast.
    private const array KEPT = [Response::HTTP_FORBIDDEN, Response::HTTP_NOT_FOUND, Response::HTTP_LOCKED, Response::HTTP_TOO_MANY_REQUESTS];

    public function __construct(private PanelDefinition $panel, private PasswordConfirmation $confirmation, private AbilityNames $names) {}

    /** Answers a refusal of the request with its own status and page, where a save goes back to keep what the user typed. */
    public static function keepsStatus(Request $request): void
    {
        $request->attributes->set(self::class, true);
    }

    /** Answers a refusal of the request with a toast on the page that sent it. */
    public static function goesBack(Request $request): void
    {
        $request->attributes->set(self::class, false);
    }

    /** Answers a refusal of the request as the panel does by default. */
    public static function followsDefault(Request $request): void
    {
        $request->attributes->remove(self::class);
    }

    public function answer(Request $request, Response $response): Response
    {
        $exception = $response->exception ?? null;
        $status = $response->getStatusCode();
        if ($exception instanceof ValidationException && $request->hasSession()) {
            // Laravel flashes the input for a form that the server renders, and the session's store would hold it as it was typed.
            $request->session()->forget('_old_input');
        }
        if (! $exception instanceof Throwable || $status < 400) {
            return $response;
        }
        if ($exception instanceof PasswordConfirmationRequired) {
            $this->confirmation->keep($request, $exception->returnTo);

            return SessionUse::isFetch($request) ? $response : redirect($this->confirmation->url(), Response::HTTP_SEE_OTHER);
        }
        $isDenied = $exception instanceof AuthorizationException || $status === Response::HTTP_FORBIDDEN;
        if ($isDenied && ! $response->headers->has('X-CSRF-Error')) {
            Dispatch::event(AuthorizationDenied::of($this->panel, Auth::user(), $request));
        }
        // A script reads the reason, in whichever format it asks for.
        if ($status === Response::HTTP_PRECONDITION_REQUIRED && ! $request->hasHeader(Header::INERTIA)) {
            return new JsonResponse(['message' => $this->message($status, $exception)], $status);
        }
        // Laravel's page of an error, with its trace.
        $isDebugged = $status >= 500 && config()->boolean('app.debug');
        $goesBack = $request->attributes->get(self::class) === false && ! $request->isMethodSafe() && in_array($status, [Response::HTTP_FORBIDDEN, Response::HTTP_NOT_FOUND, Response::HTTP_CONFLICT], true) && ! $request->isAttemptingPrecognition();
        if ($status === Response::HTTP_UNPROCESSABLE_ENTITY || ($request->expectsJson() && ! $goesBack) || $isDebugged) {
            return $response;
        }
        $isKept = $request->attributes->getBoolean(self::class) && ($status >= 500 || in_array($status, self::KEPT, true));
        if ($goesBack) {
            $this->toast($status, $exception, null);

            return redirect()->back(fallback: $this->panel->url());
        }
        if ($request->hasHeader(Header::INERTIA) && ! $request->isMethodSafe()) {
            $retryAfter = $response->headers->get('Retry-After');
            if (! $isKept && $this->panel->serving->hasErrorNotifications) {
                $this->toast($status, $exception, $retryAfter);

                return redirect()->back(fallback: $this->panel->url());
            }
            // An action's own limit wrote its toast already.
            if ($isKept && $status === Response::HTTP_TOO_MANY_REQUESTS && ! $exception instanceof ThrottleRequestsException) {
                $this->toast($status, $exception, $retryAfter);
            }
        }

        $denial = $status === Response::HTTP_FORBIDDEN && config()->boolean('app.debug') ? $this->denial($exception) : null;
        $page = Inertia::render(PageComponent::Error->value, [
            'error' => new PageError($this->message($status, $exception), $status),
            ...($denial === null ? [] : ['denial' => $denial]),
            ...($status < 500 ? [] : ['requestId' => RequestId::current()]),
        ])->toResponse($request);
        $page->setStatusCode($status);
        foreach (['X-CSRF-Error', 'Retry-After', 'Allow', 'X-RateLimit-Limit', 'X-RateLimit-Remaining'] as $header) {
            if ($response->headers->has($header)) {
                $page->headers->set($header, $response->headers->get($header));
            }
        }

        return $page;
    }

    private function denial(Throwable $exception): ?ErrorDenial
    {
        $refusal = $exception instanceof ResourceRefusal ? $exception : $exception->getPrevious();
        if (! $refusal instanceof ResourceRefusal) {
            return null;
        }

        return new ErrorDenial(
            $refusal->ability === 'viewAny' ? $refusal->resource->navigationLabel() : Absent::Property,
            $this->names->policyMethod($refusal->ability, $refusal->resource->model()) ?? Absent::Property,
        );
    }

    private function toast(int $status, Throwable $exception, ?string $retryAfter): void
    {
        $catalog = Catalog::current();
        [$ownTitle, $ownBody] = $this->panel->serving->errors[$status] ?? [null, null];
        $written = $this->written($status, $exception);
        if (in_array($written, ['This action is unauthorized.', Response::$statusTexts[Response::HTTP_FORBIDDEN]], true)) {
            // Laravel's, where the policy says nothing.
            $written = '';
        }
        $title = match (true) {
            $written !== '' => $written,
            $ownTitle !== null => Words::text($ownTitle),
            $status === Response::HTTP_FORBIDDEN => $catalog->message('errors.forbidden'),
            $status === Response::HTTP_NOT_FOUND => $catalog->message('resources.missing'),
            $status === Response::HTTP_TOO_MANY_REQUESTS => $catalog->message('actions.throttled.title'),
            $status >= 500 => $catalog->message('resources.failed'),
            default => $this->message($status, $exception),
        };
        $toast = Notification::make($title)->status(Status::Danger);
        if ($written === '' && $ownTitle !== null) {
            $ownBody === null || $toast->body(Words::text($ownBody));
        } elseif ($status === Response::HTTP_TOO_MANY_REQUESTS && $retryAfter !== null) {
            $toast->body($catalog->message('actions.throttled.body', ['seconds' => $retryAfter]));
        }
        if ($status >= 500) {
            $toast->requestId(RequestId::current());
        }
        $toast->send();
    }

    private function message(int $status, Throwable $exception): string
    {
        return $this->written($status, $exception) ?: Response::$statusTexts[$status] ?? 'Error';
    }

    // Only what a policy or the panel writes for the user. Laravel's message of a missing record names its model.
    private function written(int $status, Throwable $exception): string
    {
        return in_array($status, [Response::HTTP_FORBIDDEN, Response::HTTP_CONFLICT, Response::HTTP_GONE, Response::HTTP_PAYMENT_REQUIRED, Response::HTTP_PRECONDITION_REQUIRED], true) ? $exception->getMessage() : '';
    }
}
