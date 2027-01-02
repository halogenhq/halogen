<?php

declare(strict_types=1);

namespace Halogen\ActivityLog;

use Halogen\PanelDefinition;
use Halogen\PanelResources;
use Halogen\Panels;
use Halogen\Resource;
use Halogen\Tenancy\CurrentTenant;
use Halogen\Tenancy\Tenant;
use Halogen\Transfers\PanelSession;
use Illuminate\Contracts\Auth\Authenticatable;
use Illuminate\Contracts\Foundation\Application;
use Illuminate\Database\Eloquent\Model;
use LogicException;

/** Logs what the application does to a record outside the panel, such as in a job. The panel logs its own writes. */
final readonly class ActivityLog
{
    /** @internal */
    public function __construct(private Application $app, private Panels $panels) {}

    /**
     * Adds the event to the record's timeline, which words it from the panel's message `activity.event.{event}`.
     *
     * @param  class-string<\Halogen\Resource<*>>  $resource
     * @param  int|string|null  $actor  The user's key.
     * @param  Model|null  $tenant  The one that the work ran under, where the panel has tenants.
     * @param  string|null  $panel  Its ID. Null for the request's, or else the only one.
     */
    public function record(string $event, string $resource, Model $record, int|string|null $actor = null, ?Model $tenant = null, ?string $panel = null): void
    {
        $definition = $this->panel($panel);
        $settings = $definition->activityLog ?? throw new LogicException("The [{$definition->id}] panel keeps no activity log to write in: add activityLog() to it.");
        $on = PanelResources::build($definition, $this->app)[$resource] ?? throw new LogicException("The [{$definition->id}] panel has no resource {$resource}: add it to resources().");
        $key = $record->getKey();
        $under = $tenant?->getKey();
        $settings->model::query()->forceCreate([
            'user_id' => $actor === null ? null : (string) $actor,
            'panel' => $definition->id,
            'resource' => $on->declaredPath(),
            'record_key' => is_scalar($key) ? (string) $key : throw new LogicException('A record without a key has no timeline.'),
            'record_title' => $this->titleOf($definition, $on, $record, $tenant),
            'event' => $event,
            'tenant' => is_scalar($under) ? (string) $under : null,
            'changes' => [],
        ]);
    }

    /** The URL of the Activity page in the panel of the request, under its tenant, with the entries of these users or of all. */
    public static function url(Authenticatable ...$users): string
    {
        $panel = app(PanelDefinition::class);
        if ($panel->activityLog?->ability === null) {
            throw new LogicException("The [{$panel->id}] panel has no activityLogPageFor().");
        }
        $tenant = app(CurrentTenant::class)->get();
        $keys = array_map(fn (Authenticatable $user): string => ActivityReader::text($user->getAuthIdentifier()), array_values($users));

        return route("halogen.{$panel->id}.activity.index", [
            ...($tenant === null ? [] : ['tenant' => $panel->tenancy->keyOf($tenant)]),
            ...($keys === [] ? [] : ['filter' => ['user_id' => $keys]]),
        ]);
    }

    /** @param \Halogen\Resource<Model> $resource */
    private function titleOf(PanelDefinition $panel, Resource $resource, Model $record, ?Model $tenant): ?string
    {
        $title = fn (): ?string => $this->app->make(ActivityRecorder::class)->titleOf($resource, $record);
        if ($this->app->bound(PanelDefinition::class) && $this->app->make(PanelDefinition::class) === $panel) {
            return $title();
        }

        // The panel's languages say which one names the record.
        return $this->app->make(PanelSession::class)->under($panel, $tenant instanceof Tenant ? $tenant : null, $title);
    }

    private function panel(?string $id): PanelDefinition
    {
        $all = $this->panels->all();

        return match (true) {
            $id !== null => $this->panels->get($id),
            $this->app->bound(PanelDefinition::class) => $this->app->make(PanelDefinition::class),
            count($all) === 1 => $all[array_key_first($all)],
            default => throw new LogicException('Name the panel whose log takes the entry: the application has more than one.'),
        };
    }
}
