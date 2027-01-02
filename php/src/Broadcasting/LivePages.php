<?php

declare(strict_types=1);

namespace Halogen\Broadcasting;

use Closure;
use Halogen\HasNavigationBadge;
use Halogen\Http\ResourceAccess;
use Halogen\PanelDefinition;
use Halogen\PanelResources;
use Halogen\Panels;
use Halogen\Resource;
use Halogen\Schema\BroadcastEvent;
use Halogen\Tenancy\CurrentTenant;
use Halogen\Widgets\EagerProp;
use Halogen\Widgets\Placement;
use Halogen\Widgets\ResourceWidget;
use Halogen\Widgets\Widget;
use Illuminate\Broadcasting\PrivateChannel;
use Illuminate\Contracts\Auth\Authenticatable;
use Illuminate\Database\Eloquent\Model;
use Illuminate\Support\Facades\Auth;
use Inertia\DeferProp;
use Inertia\LiveProp;
use Inertia\Mergeable;
use Inertia\OptionalProp;

/**
 * What the props of the panel's pages follow, each of which the browser loads again under its user's own checks. Without a
 * server to listen to, they follow nothing.
 *
 * @internal
 */
final readonly class LivePages
{
    // How long a page gathers the changes of records, so that a run on many reloads it once.
    private const int THROTTLE = 2_000;

    // The parts of a list that follow its records.
    private const array ROWS = ['records', 'can', 'recordActions', 'recordIconNodes', 'bulkActions', 'recordVersions', 'recordUrls', 'groups', 'boardColumns', 'plannerRows', 'recordParents'];

    private const array COUNTS = ['pageSummaries', 'allSummaries', 'searchCapped', 'tabCounts', 'actionBadges'];

    public function __construct(
        private PanelDefinition $panel,
        private Panels $panels,
        private PanelResources $resources,
        private ResourceAccess $access,
        private CurrentTenant $tenant,
    ) {}

    public function isConnected(): bool
    {
        return $this->channels() !== null;
    }

    /**
     * @param  \Halogen\Resource<Model>  $resource
     * @return list<LiveListener>
     */
    public function ofResource(Resource $resource): array
    {
        $channels = $this->channels();

        $own = $channels?->resource($resource->path());

        return $channels === null ? [] : [
            ...($own === null ? [] : [new LiveListener($own, BroadcastEvent::RecordsChanged->value)]),
            ...self::ofHost($channels, $resource),
        ];
    }

    /**
     * The records of a table, a calendar or a planner widget, and those of the models that it is `live()` with, where the user may list them.
     *
     * @param  Placement<*>  $placed
     * @param  Widget<*>  $widget
     * @return list<LiveListener>
     */
    public function ofWidget(Placement $placed, Widget $widget): array
    {
        if (! $this->isConnected()) {
            return [];
        }

        return $this->ofResources([
            ...($widget instanceof ResourceWidget ? [$this->resources->get($widget->resource())] : []),
            ...array_filter(array_map($this->resources->ofModel(...), $placed->models)),
        ]);
    }

    /**
     * @param  array<\Halogen\Resource<Model>>  $resources
     * @return list<LiveListener>
     */
    public function ofResources(array $resources): array
    {
        $listed = array_filter($resources, $this->access->shares(...));

        return array_merge([], ...array_map($this->ofResource(...), array_values($listed)));
    }

    /**
     * What the badges of the sidebar follow: one channel of the panel's, however many there are, and the application's own.
     *
     * @return list<LiveListener>
     */
    public function ofNavigation(): array
    {
        $channels = $this->channels();
        $resources = $channels === null ? [] : array_filter($this->resources->all(), fn (Resource $resource): bool => self::isCounted($resource) && $this->access->allows($resource, 'viewAny'));

        return $channels === null || $resources === [] ? [] : [
            new LiveListener($channels->navigation(), BroadcastEvent::HalogenNavigationBadges->value),
            ...array_merge(...array_map(fn (Resource $resource): array => self::ofHost($channels, $resource), array_values($resources))),
        ];
    }

    /**
     * @param  \Halogen\Resource<Model>  $resource
     */
    public static function isCounted(Resource $resource): bool
    {
        return $resource instanceof HasNavigationBadge && $resource->hasNavigation();
    }

    /** @return list<LiveListener> */
    public function ofUser(Authenticatable $user, BroadcastEvent $event): array
    {
        $channel = $this->isConnected() ? Channels::user($this->panels, $user) : null;

        return $channel === null ? [] : [new LiveListener($channel, $event->value)];
    }

    /**
     * @param  \Halogen\Resource<Model>  $resource
     * @param  array<string, mixed>  $props
     * @return array<string, mixed>
     */
    public function ofList(Resource $resource, array $props): array
    {
        $listeners = $this->ofResource($resource);
        // Inertia can't reload what it merges page by page. The list does it, on an event that its counts follow.
        $isMerged = ($props['records'] ?? null) instanceof Mergeable;
        foreach ($isMerged ? self::COUNTS : [...self::ROWS, ...self::COUNTS] as $name) {
            $prop = $props[$name] ?? null;
            if ($prop instanceof Closure || $prop instanceof DeferProp || $prop instanceof OptionalProp) {
                $props[$name] = self::live($prop, $listeners);
            }
        }

        return $props;
    }

    /**
     * An open form follows the record by its primary key, since a save may change the key of its URL.
     *
     * @param  \Halogen\Resource<Model>  $resource
     * @return array<string, mixed>
     */
    public function ofRecord(Resource $resource, Model $record, mixed $values): array
    {
        $key = $record->getKey();
        $channel = is_int($key) || is_string($key) ? $this->channels()?->record($resource->path(), $key) : null;

        return $channel === null ? [] : [
            'record' => self::live(fn (): mixed => $values, [new LiveListener($channel, BroadcastEvent::RecordsChanged->value)], null),
            // The channel on which its editors show each other.
            'presence' => $channel,
        ];
    }

    /**
     * @template TProp of Closure|DeferProp|EagerProp|OptionalProp
     *
     * @param  TProp  $prop
     * @param  list<LiveListener>  $listeners
     * @return TProp|LiveProp
     */
    public static function live(Closure|DeferProp|EagerProp|OptionalProp $prop, array $listeners, ?int $throttle = self::THROTTLE): Closure|DeferProp|EagerProp|OptionalProp|LiveProp
    {
        foreach ($listeners as $listener) {
            $channel = new PrivateChannel($listener->channel);
            $prop = $prop instanceof Closure ? new LiveProp($prop, $listener->event, $channel, $throttle) : $prop->live($listener->event, $channel, $throttle);
        }

        return $prop;
    }

    private function channels(): ?Channels
    {
        // A channel is a user's to follow.
        return Auth::guest() || ReverbServer::of($this->panel) === null ? null : Channels::of($this->panel, $this->tenant->get());
    }

    /**
     * @param  \Halogen\Resource<Model>  $resource
     * @return list<LiveListener>
     */
    private static function ofHost(Channels $channels, Resource $resource): array
    {
        return array_map(fn (array $followed): LiveListener => new LiveListener($channels->host($followed[1]), $followed[0]), $resource->resolveTable()->liveEvents);
    }
}
