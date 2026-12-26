<?php

declare(strict_types=1);

namespace Halogen\Http;

use Halogen\Action\BoundAction;
use Halogen\Notification;
use Halogen\PanelDefinition;
use Halogen\Resource;
use Halogen\Schema\Status;
use Illuminate\Cache\RateLimiter;
use Illuminate\Database\Eloquent\Model;
use Illuminate\Http\Exceptions\ThrottleRequestsException;
use Illuminate\Support\Facades\Auth;

/** @internal */
final readonly class ActionThrottle
{
    public function __construct(private RateLimiter $limiter, private PanelDefinition $panel) {}

    /**
     * Counts a run before its input is read, so that what a refused input tells of the records is limited too.
     *
     * @param  Resource<*>  $resource
     */
    public function attempt(Resource $resource, BoundAction $action, ?Model $record = null): void
    {
        $limit = $action->own()?->rateLimit;
        if ($limit === null) {
            return;
        }
        $key = "halogen-action:{$this->panel->id}:".hash('sha256', serialize([$resource->path(), $action->name, $record?->getKey(), Auth::id()]));
        if ($this->limiter->increment($key, $limit->decaySeconds) <= $limit->maxAttempts) {
            return;
        }
        $seconds = max(1, $this->limiter->availableIn($key));
        $custom = $action->own()->rateLimitedNotification;
        $toast = $custom === null
            ? Notification::make(Catalog::current()->message('actions.throttled.title'))
                ->status(Status::Danger)
                ->body(Catalog::current()->message('actions.throttled.body', ['seconds' => $seconds]))
            : $custom($seconds);
        // The answer of a request that no page follows carries its own message, which the browser shows.
        $isAnswered = request()->expectsJson();
        if (! $isAnswered) {
            $toast->send();
        }
        $shown = $toast->toSchema();

        throw new ThrottleRequestsException($isAnswered ? (is_string($shown->body) ? $shown->body : $shown->title) : '', headers: ['Retry-After' => $seconds, 'X-RateLimit-Limit' => $limit->maxAttempts, 'X-RateLimit-Remaining' => 0]);
    }
}
