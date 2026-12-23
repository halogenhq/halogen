<?php

declare(strict_types=1);

namespace Halogen\Broadcasting;

use Closure;
use Halogen\Events\ActionRan;
use Halogen\Events\BulkActionRan;
use Halogen\Events\RecordCreated;
use Halogen\Events\RecordDeleted;
use Halogen\Events\RecordsChanged;
use Halogen\Events\RecordUpdated;
use Halogen\PanelDefinition;
use Halogen\PanelResources;
use Halogen\Support\RecordKey;
use Halogen\Tenancy\CurrentTenant;
use Illuminate\Container\Attributes\Scoped;
use Illuminate\Contracts\Foundation\Application;

/**
 * Tells the open pages of the panel's writes, once each commits. A run on many records tells of them together.
 *
 * @internal
 *
 * @phpstan-type Change array{panel: string, tenant: string|null, resource: string, actor: int|string, deleted: bool, isCounted: bool}
 */
#[Scoped]
final class WriteAnnouncer
{
    public const array EVENTS = [RecordCreated::class, RecordUpdated::class, RecordDeleted::class, ActionRan::class, BulkActionRan::class];

    private const int RECORDS = 100;

    // Reverb refuses a request over 10,000 bytes, which names each record's channel and holds its key.
    private const int BYTES = 9_000;

    /** @var list<array{Change, int|string}>|null Those of the run that goes on. */
    private ?array $gathered = null;

    public function __construct(private readonly Application $app, private readonly CurrentTenant $tenant) {}

    public function handle(RecordCreated|RecordUpdated|RecordDeleted|ActionRan|BulkActionRan $event): void
    {
        $panel = $this->app->bound(PanelDefinition::class) ? $this->app->make(PanelDefinition::class) : null;
        if ($panel === null || $panel->id !== $event->panel || ! $panel->isBroadcasting || $event->actor === null) {
            return;
        }
        // The pages of a nested record are under its parent.
        $resource = ($this->app->make(PanelResources::class)->all()[$event->resource] ?? null)?->around($event->record);
        if ($resource === null) {
            return;
        }
        $tenant = $this->tenant->get();
        $change = [
            'panel' => '/'.$panel->path,
            'tenant' => $tenant === null ? null : (string) RecordKey::of($tenant->getRouteKey()),
            'resource' => $resource->path(),
            'actor' => RecordKey::of($event->actor),
            'deleted' => $event instanceof RecordDeleted,
            'isCounted' => LivePages::isCounted($resource),
        ];
        $key = RecordKey::of($event->record->getKey());
        if ($this->gathered === null) {
            $this->tell([[$change, $key]]);
        } else {
            $this->gathered[] = [$change, $key];
        }
    }

    /**
     * @template TResult
     *
     * @param  Closure(): TResult  $run
     * @return TResult
     */
    public function gather(Closure $run): mixed
    {
        if ($this->gathered !== null) {
            return $run();
        }
        $this->gathered = [];
        try {
            return $run();
        } finally {
            [$written, $this->gathered] = [$this->gathered ?? [], null];
            $this->tell($written);
        }
    }

    /** @param list<array{Change, int|string}> $written */
    private function tell(array $written): void
    {
        // A record that the run deleted is told as deleted alone, whatever else the run did to it.
        usort($written, fn (array $one, array $other): int => $other[0]['deleted'] <=> $one[0]['deleted']);
        $told = $groups = $navigation = [];
        foreach ($written as [$change, $key]) {
            $channels = Channels::under($change['panel'], $change['tenant']);
            $record = serialize([$change['panel'], $change['tenant'], $change['resource'], $key]);
            if ($channels?->resource($change['resource']) === null || isset($told[$record])) {
                continue;
            }
            $told[$record] = true;
            $groups[serialize($change)] ??= ['change' => $change, 'channels' => $channels, 'keys' => []];
            $groups[serialize($change)]['keys'][] = $key;
            if ($change['isCounted']) {
                $navigation[$channels->navigation()] = true;
            }
        }
        foreach ($groups as ['change' => $change, 'channels' => $channels, 'keys' => $keys]) {
            foreach (self::parts($channels, $change['resource'], $keys) as $part) {
                broadcast(new RecordsChanged($change['panel'], $change['tenant'], $change['resource'], $part, $change['actor'], $change['deleted']))->toOthers();
            }
        }
        foreach (array_keys($navigation) as $channel) {
            broadcast(new NavigationChanged($channel))->toOthers();
        }
    }

    /**
     * @param  non-empty-list<int|string>  $keys
     * @return list<non-empty-list<int|string>>
     */
    private static function parts(Channels $channels, string $slug, array $keys): array
    {
        $parts = $part = [];
        $size = 0;
        foreach ($keys as $key) {
            $channel = $channels->record($slug, $key);
            // The request holds the payload as text, which quotes the key twice.
            $bytes = strlen((string) $key) + strlen('\"\",') + ($channel === null ? 0 : strlen($channel) + strlen('"private-",'));
            if ($part !== [] && (count($part) === self::RECORDS || $size + $bytes > self::BYTES)) {
                $parts[] = $part;
                [$part, $size] = [[], 0];
            }
            $part[] = $key;
            $size += $bytes;
        }
        $parts[] = $part;

        return $parts;
    }
}
