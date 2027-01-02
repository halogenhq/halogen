<?php

declare(strict_types=1);

namespace Halogen\Http;

use Halogen\Action\ActionKind;
use Halogen\Action\BoundAction;
use Halogen\PanelDefinition;
use Halogen\PanelResources;
use Halogen\Relations\ManagedResource;
use Halogen\Resource;
use Halogen\Support\RecordKey;
use Halogen\Tenancy\CurrentTenant;
use Illuminate\Contracts\Cache\Repository;
use Illuminate\Contracts\Encryption\StringEncrypter;
use Illuminate\Database\Eloquent\Model;
use Illuminate\Http\Request;
use Illuminate\Support\Facades\Auth;
use Illuminate\Support\Facades\URL;
use Illuminate\Support\Str;
use SensitiveParameter;

/**
 * The runs whose file a visit fetches, since an Inertia visit can't save one. A link works once, for the user who ran the
 * action. Its input waits encrypted.
 *
 * @internal
 *
 * @phpstan-type Pending array{action: string, values: array<mixed>, version?: string|null, keys?: list<string>, versions?: array<string>}
 */
final readonly class ActionDownloads
{
    private const int MINUTES = 5;

    public function __construct(private Repository $cache, private StringEncrypter $encrypter, private PanelDefinition $panel, private CurrentTenant $tenant) {}

    /**
     * Whether the run waits for such a visit. The panel keeps the file of any other run: of one on the queue, which has no
     * request to answer, of a relation manager's, whose routes have no place for the link, and one that opens over the page.
     *
     * @param  \Halogen\Resource<Model>  $resource
     */
    public static function isLink(Resource $resource, BoundAction $action): bool
    {
        $own = $action->own();

        return $own !== null && $own->isDownload && ! $own->isOpenable && ! $own->isQueued && ! $resource instanceof ManagedResource;
    }

    /**
     * @param  \Halogen\Resource<Model>  $resource
     * @param  Pending  $pending  With the version of the record, or the keys and the versions of a selection.
     */
    public function pend(Resource $resource, ActionKind $kind, #[SensitiveParameter] array $pending, ?Model $record = null): string
    {
        $token = Str::random(40);
        $tenant = $this->tenant->get();
        $this->cache->put(self::key($token), $this->encrypter->encryptString(json_encode(['owner' => $this->owner($resource, $kind, $record), 'pending' => $pending], JSON_THROW_ON_ERROR)), now()->addMinutes(self::MINUTES));
        $lens = $kind === ActionKind::Bulk ? $resource->lens() : null;

        return URL::temporarySignedRoute(
            "halogen.{$this->panel->id}.".PanelResources::routeName($resource).($lens === null ? '' : ".lenses.{$lens->name}").match ($kind) {
                ActionKind::Record => '.action-download',
                ActionKind::Bulk => '.bulk-action-download',
                default => '.resource-action-download',
            },
            now()->addMinutes(self::MINUTES),
            [...($tenant === null ? [] : ['tenant' => $this->panel->tenancy->keyOf($tenant)]), ...PanelResources::parentParameter($resource, $record), ...($resource instanceof PageResource ? $resource->values() : []), ...($record === null ? [] : ['record' => $record->getRouteKey()]), 'token' => $token],
            absolute: false,
        );
    }

    /**
     * @param  \Halogen\Resource<Model>  $resource
     * @return Pending
     */
    public function claim(Request $request, Resource $resource, ActionKind $kind, string $token, ?Model $record = null): array
    {
        abort_unless($request->hasValidSignature(absolute: false), 403);
        $kept = $this->cache->get(self::key($token));
        abort_unless(is_string($kept), 404);
        /** @var array{owner: string, pending: Pending} $download */
        $download = json_decode($this->encrypter->decryptString($kept), true, flags: JSON_THROW_ON_ERROR);
        abort_unless($download['owner'] === $this->owner($resource, $kind, $record), 404);
        // Of two visits at once, one alone adds it.
        abort_unless($this->cache->add(self::key($token).':claimed', true, now()->addMinutes(self::MINUTES)), 404);
        $this->cache->forget(self::key($token));

        return $download['pending'];
    }

    /** @param \Halogen\Resource<Model> $resource */
    private function owner(Resource $resource, ActionKind $kind, ?Model $record): string
    {
        return hash('sha256', serialize([$this->panel->id, $this->tenant->get()?->getKey(), $resource::class, $resource->path(), $kind->name, $record === null ? null : (string) RecordKey::of($record->getRouteKey()), (string) Auth::id()]));
    }

    private static function key(string $token): string
    {
        return 'halogen-download:'.hash('sha256', $token);
    }
}
