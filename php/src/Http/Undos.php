<?php

declare(strict_types=1);

namespace Halogen\Http;

use Carbon\CarbonInterface;
use Halogen\Action\ActionKind;
use Halogen\Action\BoundAction;
use Halogen\Action\RestoreAction;
use Halogen\Assistant\UndoOrigin;
use Halogen\Notification;
use Halogen\PanelDefinition;
use Halogen\PanelResources;
use Halogen\Relations\ManagedResource;
use Halogen\Resource;
use Halogen\Schema\Action;
use Halogen\Schema\Status;
use Halogen\Support\RecordKey;
use Halogen\Tenancy\CurrentTenant;
use Illuminate\Contracts\Cache\Repository;
use Illuminate\Contracts\Encryption\StringEncrypter;
use Illuminate\Database\Eloquent\Model;
use Illuminate\Support\Facades\Auth;
use Illuminate\Support\Facades\Date;
use Illuminate\Support\Str;
use LogicException;

/**
 * What the toast of a run offers to take it back with. An undo waits encrypted under a token that works once, for the user
 * who ran the action.
 *
 * @internal
 */
final readonly class Undos
{
    private const int MINUTES = 10;

    public function __construct(
        private Repository $cache,
        private StringEncrypter $encrypter,
        private PanelDefinition $panel,
        private CurrentTenant $tenant,
        private PanelResources $resources,
        private ResourceAccess $access,
        private ResourceActions $actions,
    ) {}

    /** When an undo that is offered now ends. */
    public static function endsAt(): CarbonInterface
    {
        return Date::now()->addMinutes(self::MINUTES);
    }

    /**
     * The toast of a run, with its undo where the user may still write one of the records. One that restores, or that takes back
     * a run on one record, stays until it's closed.
     *
     * @param  \Halogen\Resource<Model>  $resource
     */
    public function offer(Resource $resource, ?Notification $toast, UndoLog $log, bool $isOfOne = false): ?Notification
    {
        // The undo is the related resource's, whose URL needs no owner.
        $resource = $resource instanceof ManagedResource ? $resource->related : $resource;
        if (! $resource->isPlaced()) {
            return $toast;
        }
        $restores = array_any($log->undos, fn (Undo $undo): bool => $undo->previous === null);
        $undos = array_values(array_filter($log->undos, fn (Undo $undo): bool => $this->allows($resource, $undo)));
        if ($undos === []) {
            return $toast;
        }
        $token = Str::random(40);
        $this->keep($resource, $token, $undos, self::endsAt()->getTimestamp(), UndoOrigin::current());

        return $this->with($toast, 'undo', Catalog::current()->message($restores ? 'actions.restore' : 'actions.undo.label'), $this->resources->url($resource, 'undo', query: ['token' => $token], isAbsolute: true), stays: $restores || $isOfOne);
    }

    /**
     * The toast of a delete, with the restore of the record that is in the trash.
     *
     * @param  \Halogen\Resource<Model>  $resource
     */
    public function offerRestore(Resource $resource, Notification $toast, Model $deleted): Notification
    {
        $resource = $resource instanceof ManagedResource ? $resource->related : $resource;
        $restore = new BoundAction('restore', ActionKind::Record, RestoreAction::make());

        return $this->offered($resource, $toast, $restore, $deleted) ?? $toast;
    }

    /**
     * The toast of a run, with the action of the resource that takes it back.
     *
     * @param  \Halogen\Resource<Model>  $resource
     * @param  class-string  $class
     */
    public function offerAction(Resource $resource, ?Notification $toast, string $class, Model $record): ?Notification
    {
        $action = $this->actions->placedOnRecord($resource, $class)
            ?? throw new LogicException("{$class} can't undo a run of ".$resource::class.': place it on the rows, or in the header of a record\'s page.');
        if ($action->own()?->isDownload || $action->fields !== [] || $action->isVersioned()) {
            throw new LogicException("{$class} can't undo a run from a toast: it asks for more, requires a version, or answers with a file.");
        }

        return $this->offered($resource, $toast, $action, $record) ?? $toast;
    }

    /**
     * Takes the undo of a token, once.
     *
     * @param  \Halogen\Resource<Model>  $resource
     * @return array{list<Undo>, int, ?UndoOrigin} With the time that it ends, and the assistant's call that it takes back.
     */
    public function claim(Resource $resource, string $token): array
    {
        $kept = $this->cache->get(self::key($token));
        abort_unless(is_string($kept), 404);
        /** @var array{owner: string, ends: int, undos: list<array{key: int|string, previous: array<string, mixed>|null, version: string|null}>, call?: mixed} $pending */
        $pending = json_decode($this->encrypter->decryptString($kept), true, flags: JSON_THROW_ON_ERROR);
        abort_unless($pending['owner'] === $this->owner($resource), 404);
        // Of two requests at once, one alone adds it.
        abort_unless($this->cache->add(self::key($token).':claimed', true, self::endsAt()), 404);
        $this->cache->forget(self::key($token));

        return [array_map(fn (array $undo): Undo => new Undo($undo['key'], $undo['previous'], $undo['version']), $pending['undos']), $pending['ends'], UndoOrigin::read($pending['call'] ?? null)];
    }

    /**
     * Lets an undo that wrote nothing run again within its time, and tells whether it may.
     *
     * @param  \Halogen\Resource<Model>  $resource
     * @param  list<Undo>  $undos
     */
    public function giveBack(Resource $resource, string $token, array $undos, int $ends, ?UndoOrigin $call): bool
    {
        if ($ends <= Date::now()->getTimestamp()) {
            return false;
        }
        $this->keep($resource, $token, $undos, $ends, $call);

        return $this->cache->forget(self::key($token).':claimed');
    }

    /**
     * @param  \Halogen\Resource<Model>  $resource
     * @param  list<Undo>  $undos
     */
    private function keep(Resource $resource, string $token, array $undos, int $ends, ?UndoOrigin $call): void
    {
        $this->cache->put(
            self::key($token),
            $this->encrypter->encryptString(json_encode(['owner' => $this->owner($resource), 'ends' => $ends, 'undos' => $undos, 'call' => $call?->toArray()], JSON_THROW_ON_ERROR)),
            Date::createFromTimestamp($ends),
        );
    }

    /** @param \Halogen\Resource<Model> $resource */
    private function allows(Resource $resource, Undo $undo): bool
    {
        $record = $resource->reachedQuery()->whereKey($undo->key)->first();

        return $record !== null && ($undo->previous === null
            ? $this->access->mayRestore($resource, $record)
            : $this->access->allows($resource, 'update', $record));
    }

    /**
     * Null where the user no longer reaches the record, or may not run the action on it.
     *
     * @param  \Halogen\Resource<Model>  $resource
     */
    private function offered(Resource $resource, ?Notification $toast, BoundAction $action, Model $record): ?Notification
    {
        $found = $resource->isPlaced() ? $resource->reachedQuery()->whereKey($record->getKey())->first() : null;
        if ($found === null || ! $action->isVisible($found) || $action->isDisabled($found) || $this->access->answers($resource, $action, $found)->denied()) {
            return null;
        }

        return $this->with($toast, $action->name, $action->label(), $this->resources->url($resource, 'record-action', $found, ['action' => $action->name], isAbsolute: true));
    }

    private function with(?Notification $toast, string $name, string $label, string $url, bool $stays = true): Notification
    {
        $toast ??= Notification::make(Catalog::current()->message('actions.done'))->status(Status::Success);

        return ($stays ? $toast->persistent() : $toast)->action(new Action($label, $name, requiresConfirmation: false, close: true, runUrl: $url));
    }

    /** @param \Halogen\Resource<Model> $resource */
    private function owner(Resource $resource): string
    {
        $tenant = $this->tenant->get();

        return hash('sha256', serialize([$this->panel->id, $tenant === null ? null : (string) RecordKey::of($tenant->getKey()), $resource::class, $resource->path(), (string) Auth::id()]));
    }

    private static function key(string $token): string
    {
        return 'halogen-undo:'.hash('sha256', $token);
    }
}
