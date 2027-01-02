<?php

declare(strict_types=1);

namespace Halogen\Http;

use Illuminate\Contracts\Session\Session;
use Illuminate\Contracts\Support\MessageBag as MessageBagContract;
use Illuminate\Http\Request;
use Illuminate\Session\Store;
use Illuminate\Support\MessageBag;
use Illuminate\Support\ViewErrorBag;
use Inertia\Support\Header;
use Inertia\Support\SessionKey;
use Symfony\Component\HttpFoundation\Response;

// Gives a write's answer to the page of the tab that sent it, whatever another tab asks for in between.
/** @internal */
final class TabAnswers
{
    // The renderer sends its tab's name with each visit, and the browser again with the page that a redirect leads to.
    private const string TAB = 'X-Halogen-Tab';

    // The tab whose write flashed what the session holds.
    private const string FLASHED_BY = 'halogen.flashed_by';

    private const string WAITING = 'halogen.waiting_answers';

    private const int SECONDS = 60;

    // Puts the answer to another tab aside, and brings back the one that waits for the request's own.
    public static function take(Request $request, Store $session): void
    {
        $tab = self::tab($request);
        $now = now()->getTimestamp();
        /** @var array<string, array{until: int, flash: array<string, mixed>, errors: array<string, array<string, array<string>>>}> $waiting */
        $waiting = $session->pull(self::WAITING, []);
        $waiting = array_filter($waiting, static fn (array $answer): bool => $answer['until'] > $now);
        $other = $session->pull(self::FLASHED_BY);
        if (is_string($other) && $other !== $tab) {
            /** @var array<string, mixed> $flash */
            $flash = $session->pull(SessionKey::FLASH_DATA, []);
            $errors = self::messages($session->pull('errors'));
            if ($flash !== [] || $errors !== []) {
                $waiting[$other] = ['until' => $now + self::SECONDS, 'flash' => $flash, 'errors' => $errors];
            }
        }
        if (isset($waiting[$tab])) {
            ['flash' => $flash, 'errors' => $errors] = $waiting[$tab];
            unset($waiting[$tab]);
            if ($flash !== []) {
                $session->now(SessionKey::FLASH_DATA, $flash);
            }
            if ($errors !== []) {
                $session->now('errors', self::bags($errors));
            }
        }
        if ($waiting !== []) {
            $session->put(self::WAITING, $waiting);
        }
    }

    // A browser that loads the next page whole names no tab, so what waits there is for whoever asks next.
    public static function leave(Request $request, Store $session, Response $response): void
    {
        $tab = self::tab($request);
        if ($tab !== '' && ! $response->headers->has(Header::LOCATION)) {
            $session->put(self::FLASHED_BY, $tab);
        }
    }

    // Another user has the session.
    public static function forget(Session $session): void
    {
        $session->forget(self::WAITING);
        if ($session->pull(self::FLASHED_BY) !== null) {
            $session->forget([SessionKey::FLASH_DATA, 'errors']);
        }
    }

    private static function tab(Request $request): string
    {
        return $request->headers->get(self::TAB) ?? '';
    }

    // A session that is kept as JSON keeps the errors' objects under their own key alone.
    /** @return array<string, array<string, array<string>>> */
    private static function messages(mixed $errors): array
    {
        /** @var array<string, array<string, array<string>>> */
        return $errors instanceof ViewErrorBag ? array_map(static fn (MessageBagContract $bag): array => $bag->getMessages(), $errors->getBags()) : [];
    }

    /** @param array<string, array<string, array<string>>> $errors */
    private static function bags(array $errors): ViewErrorBag
    {
        $bags = new ViewErrorBag;
        foreach ($errors as $name => $messages) {
            $bags->put($name, new MessageBag($messages));
        }

        return $bags;
    }
}
