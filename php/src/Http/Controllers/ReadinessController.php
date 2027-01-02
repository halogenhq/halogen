<?php

declare(strict_types=1);

namespace Halogen\Http\Controllers;

use Halogen\Doctor\Checkup;
use Halogen\PanelDefinition;
use Halogen\Panels;
use Illuminate\Contracts\Cache\LockProvider;
use Illuminate\Http\Response;
use Illuminate\Support\Facades\Cache;
use Illuminate\Support\Facades\Log;
use Throwable;

/** @internal */
final readonly class ReadinessController
{
    private const int LIFETIME_SECONDS = 10;

    private const int CHECK_SECONDS = 30;

    public function __invoke(Panels $panels, Checkup $checkup, string $panel): Response
    {
        return response()->noContent($this->isReady($panels, $checkup, $panel) ? 204 : 503);
    }

    // A check reads the columns of every table and writes a file, so the server keeps its result, in files of its own,
    // since the cache that the servers share may be what is down.
    private function isReady(Panels $panels, Checkup $checkup, string $panel): bool
    {
        $isReady = null;
        $check = function () use (&$isReady, $panels, $checkup, $panel): bool {
            return $isReady ??= rescue(fn (): bool => $this->passes($checkup, $panels->get($panel)), false);
        };
        $key = "halogen.ready:{$panel}";
        try {
            $server = Cache::store('file');
            $locks = $server->getStore();
            $remember = fn (): bool => (bool) $server->remember($key, self::LIFETIME_SECONDS, $check);
            if ($server->has($key) || ! $locks instanceof LockProvider) {
                return $remember();
            }

            // The requests that come during a check wait for its result.
            return (bool) $locks->lock("{$key}:check", self::CHECK_SECONDS)->block(self::CHECK_SECONDS, $remember);
        } catch (Throwable $error) {
            report($error);

            return $check();
        }
    }

    // The answer is public and tells nobody why, so the log does, once for as long as the reason stays.
    private function passes(Checkup $checkup, PanelDefinition $panel): bool
    {
        $blockers = $checkup->blockers($panel);
        rescue(function () use ($panel, $blockers): void {
            $server = Cache::store('file');
            $key = "halogen.unready:{$panel->id}";
            if ($blockers === []) {
                $server->forget($key);
            } elseif ($server->get($key) !== $blockers) {
                Log::warning("The [{$panel->id}] panel isn't ready: ".implode(' ', $blockers));
                $server->forever($key, $blockers);
            }
        });

        return $blockers === [];
    }
}
