<?php

declare(strict_types=1);

namespace Halogen\Http\Controllers;

use Halogen\Broadcasting\Channels;
use Halogen\Broadcasting\ReverbServer;
use Halogen\Http\RecordQuery;
use Halogen\Http\ResourceAccess;
use Halogen\Http\SharedPanel;
use Halogen\PanelDefinition;
use Halogen\PanelResources;
use Halogen\Panels;
use Halogen\Resource;
use Halogen\Schema\PresenceMember;
use Halogen\Tenancy\CurrentTenant;
use Illuminate\Contracts\Auth\Authenticatable;
use Illuminate\Contracts\Broadcasting\Factory;
use Illuminate\Database\Eloquent\Model;
use Illuminate\Http\JsonResponse;
use Illuminate\Http\Request;
use Illuminate\Support\Str;

/**
 * Lets a page listen to a channel of the panel's. The panel's middleware admitted the user, and the tenant that the URL
 * names, and no channel of another tenant passes. The application's own channels, in `routes/channels.php`, stay with it.
 *
 * @internal
 */
final readonly class BroadcastingController
{
    public function __construct(private PanelDefinition $panel, private Panels $panels, private PanelResources $resources, private ResourceAccess $access, private CurrentTenant $tenant) {}

    public function __invoke(Request $request, Factory $broadcasting, SharedPanel $shared): JsonResponse
    {
        [$channel, $socket, $user] = [$request->input('channel_name'), $request->input('socket_id'), $request->user()];
        abort_unless(is_string($channel) && is_string($socket) && preg_match('/^\d+\.\d+$/D', $socket) === 1 && $user !== null && ReverbServer::of($this->panel) !== null, 403);
        $isPresence = str_starts_with($channel, 'presence-');
        abort_unless($isPresence || str_starts_with($channel, 'private-'), 403);
        $name = Str::after($channel, '-');
        abort_unless($isPresence ? $this->opensRecord($name) : $this->hears($name, $user), 403);

        // The broadcaster signs the names that this decided on, and nothing else of the request.
        $signed = Request::create($request->url(), 'POST', ['channel_name' => $channel, 'socket_id' => $socket]);
        $signed->setUserResolver(fn (): Authenticatable => $user);

        $shown = $shared->user($user);

        return response()->json($broadcasting->connection()->validAuthenticationResponse($signed, $isPresence ? (array) new PresenceMember($shown->avatarUrl, $shown->id, $shown->name)->jsonSerialize() : true));
    }

    private function hears(string $name, Authenticatable $user): bool
    {
        if ($name === Channels::user($this->panels, $user)) {
            return true;
        }
        $channels = $this->channels();
        if ($channels === null) {
            return false;
        }

        return $name === $channels->navigation()
            || $this->listsAny($name, $channels)
            || $this->opensRecord($name);
    }

    /** Whether the user lists the records of a resource whose list follows the channel. */
    private function listsAny(string $name, Channels $channels): bool
    {
        return array_any($this->resources->all(), function (Resource $resource) use ($name, $channels): bool {
            $followed = array_map(fn (array $event): string => $channels->host($event[1]), $resource->resolveTable()->liveEvents);

            return in_array($name, [$channels->resource($resource->path()), ...$followed], true) && $this->access->allows($resource, 'viewAny');
        });
    }

    private function opensRecord(string $name): bool
    {
        $channels = $this->channels();
        $resource = $channels === null ? null : array_find($this->resources->all(), fn (Resource $resource): bool => str_starts_with($name, $channels->resource($resource->path()).'.'));
        if ($channels === null || $resource === null) {
            return false;
        }
        $key = Str::after($name, $channels->resource($resource->path()).'.');
        $query = $resource->scopedQuery();
        $record = $channels->record($resource->path(), $key) === $name ? RecordQuery::whereKeyIs($query, $query->getModel()->getKeyName(), $key)->first() : null;

        return $record instanceof Model && ($this->access->allows($resource, 'view', $record) || $this->access->allows($resource, 'update', $record));
    }

    /** Null at the panel's own endpoint where it has tenants, which authorizes the user's channel alone. */
    private function channels(): ?Channels
    {
        $tenant = $this->tenant->get();

        return $this->panel->tenant !== null && $tenant === null ? null : Channels::of($this->panel, $tenant);
    }
}
