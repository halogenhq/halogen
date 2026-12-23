<?php

declare(strict_types=1);

namespace Halogen\Http;

use Halogen\Action\BoundAction;
use Halogen\PanelDefinition;
use Halogen\PanelResources;
use Halogen\Resource;
use Halogen\Support\RecordKey;
use Halogen\Tenancy\CurrentTenant;
use Illuminate\Contracts\Cache\Repository;
use Illuminate\Contracts\Encryption\StringEncrypter;
use Illuminate\Database\Eloquent\Model;
use Illuminate\Support\Facades\Auth;
use Illuminate\Support\Facades\URL;
use Illuminate\Support\Str;
use SensitiveParameter;

/**
 * The runs whose file a visit fetches, since an Inertia visit can't save one. A link works once, for the user who ran the
 * action. Its input waits encrypted.
 *
 * @internal
 */
final readonly class ActionDownloads
{
    private const int MINUTES = 5;

    public function __construct(private Repository $cache, private StringEncrypter $encrypter, private PanelDefinition $panel, private CurrentTenant $tenant) {}

    /**
     * @param  \Halogen\Resource<Model>  $resource
     * @param  array<mixed>  $values
     */
    public function pend(Resource $resource, BoundAction $action, Model $record, #[SensitiveParameter] array $values, ?string $version): string
    {
        $token = Str::random(40);
        $tenant = $this->tenant->get();
        $this->cache->put(self::key($token), $this->encrypter->encryptString(json_encode([
            'owner' => $this->owner($resource, $record),
            'action' => $action->name,
            'values' => $values,
            'version' => $version,
        ], JSON_THROW_ON_ERROR)), now()->addMinutes(self::MINUTES));

        return URL::temporarySignedRoute(
            "halogen.{$this->panel->id}.".PanelResources::routeName($resource).'.action-download',
            now()->addMinutes(self::MINUTES),
            [...($tenant === null ? [] : ['tenant' => $this->panel->tenancy->keyOf($tenant)]), ...PanelResources::parentParameter($resource, $record), 'record' => $record->getRouteKey(), 'token' => $token],
            absolute: false,
        );
    }

    /**
     * @param  \Halogen\Resource<Model>  $resource
     * @return array{action: string, values: array<mixed>, version: string|null}
     */
    public function claim(Resource $resource, Model $record, string $token): array
    {
        $kept = $this->cache->get(self::key($token));
        abort_unless(is_string($kept), 404);
        /** @var array{owner: string, action: string, values: array<mixed>, version: string|null} $pending */
        $pending = json_decode($this->encrypter->decryptString($kept), true, flags: JSON_THROW_ON_ERROR);
        abort_unless($pending['owner'] === $this->owner($resource, $record), 404);
        // Of two visits at once, one alone adds it.
        abort_unless($this->cache->add(self::key($token).':claimed', true, now()->addMinutes(self::MINUTES)), 404);
        $this->cache->forget(self::key($token));

        return $pending;
    }

    /** @param \Halogen\Resource<Model> $resource */
    private function owner(Resource $resource, Model $record): string
    {
        return hash('sha256', serialize([$this->panel->id, $this->tenant->get()?->getKey(), $resource::class, $resource->path(), (string) RecordKey::of($record->getRouteKey()), (string) Auth::id()]));
    }

    private static function key(string $token): string
    {
        return 'halogen-download:'.hash('sha256', $token);
    }
}
