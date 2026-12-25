<?php

declare(strict_types=1);

namespace Halogen\Http\Controllers;

use Halogen\Broadcasting\Channels;
use Halogen\Broadcasting\ReverbServer;
use Halogen\Collaboration\DocumentAccess;
use Halogen\Http\NestedResources;
use Halogen\Http\PageResource;
use Halogen\Http\RecordQuery;
use Halogen\Http\ResourceAccess;
use Halogen\Http\SharedPanel;
use Halogen\PanelDefinition;
use Halogen\PanelResources;
use Halogen\Panels;
use Halogen\Resource;
use Halogen\Schema\PresenceMember;
use Halogen\Table\Lens;
use Halogen\Table\Table;
use Halogen\Tenancy\CurrentTenant;
use Halogen\Tenancy\Subscription;
use Illuminate\Auth\Access\AuthorizationException;
use Illuminate\Contracts\Auth\Authenticatable;
use Illuminate\Contracts\Broadcasting\Factory;
use Illuminate\Database\Eloquent\Model;
use Illuminate\Database\Eloquent\ModelNotFoundException;
use Illuminate\Http\JsonResponse;
use Illuminate\Http\Request;
use Illuminate\Support\Str;
use Symfony\Component\HttpKernel\Exception\HttpExceptionInterface;

/**
 * Lets a page listen to a channel of the panel's. The panel's middleware admitted the user, and the tenant that the URL
 * names, and no channel of another tenant passes. The application's own channels, in `routes/channels.php`, stay with it.
 *
 * @internal
 */
final readonly class BroadcastingController
{
    public function __construct(private PanelDefinition $panel, private Panels $panels, private PanelResources $resources, private NestedResources $nested, private ResourceAccess $access, private CurrentTenant $tenant, private DocumentAccess $documents, private Subscription $subscription) {}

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
            || $this->lists($name, $channels)
            || $this->listsAny($name, $channels)
            || $this->opensRecord($name)
            || $this->joinsDocument($name, $channels)
            || $this->discussesPage($name, $channels);
    }

    /** Whether the user may write the document now, as its own route asks. */
    private function joinsDocument(string $name, Channels $channels): bool
    {
        [$slug, $key, $field] = $channels->documentOf($name) ?? ['', '', ''];
        if ($slug === '' || $channels->document($slug, $key, $field) !== $name) {
            return false;
        }
        try {
            $resource = $this->nested->at($slug);
            $query = $resource?->scopedQuery();
            if ($resource === null || $query === null || ! $this->subscription->opens($resource)) {
                return false;
            }
            $this->documents->join($resource, RecordQuery::whereKeyIs($query, $query->getModel()->getKeyName(), $key), $field);

            return true;
        } catch (AuthorizationException|HttpExceptionInterface|ModelNotFoundException) {
            return false;
        }
    }

    /** Whether the user opens a page whose discussion the channel tells of. */
    private function discussesPage(string $name, Channels $channels): bool
    {
        $page = array_find($this->resources->pages(), fn (PageResource $page): bool => $channels->resource($page->path()) === $name);

        return $page !== null && $page->hasDiscussions() && $this->panel->collaboration->discussions !== null && $this->access->allows($page, 'viewAny');
    }

    /** Whether the user lists the records of a resource, one of whose lists follows the application's own channel. */
    private function listsAny(string $name, Channels $channels): bool
    {
        return array_any($this->resources->all(), function (Resource $resource) use ($name, $channels): bool {
            $tables = [$resource->resolveTable(), ...array_map(fn (Lens $lens): Table => $lens->resolveTable(), $resource->resolveLenses())];
            $followed = array_map(fn (array $event): string => $channels->host($event[1]), array_merge(...array_map(fn (Table $table): array => $table->liveEvents, $tables)));

            return in_array($name, $followed, true) && $this->access->shares($resource);
        });
    }

    private function opensRecord(string $name): bool
    {
        $channels = $this->channels();
        $resource = $channels === null ? null : $this->resourceOf($name, $channels);
        if ($channels === null || $resource === null) {
            return false;
        }
        $key = Str::after($name, $channels->resource($resource->path()).'.');
        $query = $resource->scopedQuery();
        $record = $channels->record($resource->path(), $key) === $name ? RecordQuery::whereKeyIs($query, $query->getModel()->getKeyName(), $key)->first() : null;

        return $record instanceof Model && ($this->access->allows($resource, 'view', $record) || $this->access->allows($resource, 'update', $record));
    }

    private function lists(string $name, Channels $channels): bool
    {
        $resource = $this->resourceOf($name, $channels);

        return $resource !== null && $channels->resource($resource->path()) === $name && $this->access->allows($resource, 'viewAny');
    }

    /** @return \Halogen\Resource<Model>|null A nested one is under the parent that the channel names, which the user may view. */
    private function resourceOf(string $name, Channels $channels): ?Resource
    {
        $slug = $channels->slugOf($name);
        try {
            $resource = $slug === null ? null : $this->nested->at($slug);

            return $resource === null || ! $this->subscription->opens($resource) ? null : $resource;
        } catch (AuthorizationException|ModelNotFoundException) {
            return null;
        }
    }

    /** Null at the panel's own endpoint where it has tenants, which authorizes the user's channel alone. */
    private function channels(): ?Channels
    {
        $tenant = $this->tenant->get();

        return $this->panel->tenant !== null && $tenant === null ? null : Channels::of($this->panel, $tenant);
    }
}
