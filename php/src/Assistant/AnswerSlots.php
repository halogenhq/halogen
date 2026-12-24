<?php

declare(strict_types=1);

namespace Halogen\Assistant;

use Closure;
use Halogen\PanelDefinition;
use Illuminate\Contracts\Auth\Authenticatable;
use Illuminate\Contracts\Cache\Lock;
use Illuminate\Support\Facades\Cache;
use Symfony\Component\HttpFoundation\StreamedResponse;
use Throwable;

/**
 * How many answers of a user run, and how many pages of theirs follow one, at the same time. Each keeps a worker of the
 * server.
 *
 * @internal
 */
final readonly class AnswerSlots
{
    public const int RUNS = 3;

    public const int FOLLOWERS = 5;

    // Past the longest answer, for the slot of a worker that died.
    private const int SECONDS = 600;

    public function __construct(private PanelDefinition $panel) {}

    /**
     * Holds a slot from before the response is made until it is sent.
     *
     * @param  'followers'|'runs'  $of
     * @param  Closure(): StreamedResponse  $respond
     * @return StreamedResponse|null Null where the user has no slot left.
     */
    public function hold(Authenticatable $user, string $of, Closure $respond): ?StreamedResponse
    {
        $slot = $this->take("halogen.assistant.{$of}:{$this->panel->userProvider()}:".json_encode($user->getAuthIdentifier()), $of === 'runs' ? self::RUNS : self::FOLLOWERS);
        if ($slot === null) {
            return null;
        }
        try {
            $response = $respond();
        } catch (Throwable $refused) {
            $slot->release();
            throw $refused;
        }
        $send = $response->getCallback();

        return $response->setCallback(function () use ($send, $slot): void {
            try {
                $send === null ? null : $send();
            } finally {
                $slot->release();
            }
        });
    }

    private function take(string $name, int $most): ?Lock
    {
        foreach (range(1, $most) as $at) {
            $slot = Cache::lock("{$name}:{$at}", self::SECONDS);
            if ($slot->get()) {
                return $slot;
            }
        }

        return null;
    }
}
