<?php

declare(strict_types=1);

namespace Halogen\Transfers;

use Halogen\I18n\Timezone;
use Halogen\PanelDefinition;
use Halogen\PanelPage;
use Halogen\PanelResources;
use Halogen\Relations\ManagedResource;
use Halogen\Resource;
use Halogen\Support\RecordKey;
use Halogen\Tenancy\CurrentTenant;
use Illuminate\Database\Eloquent\Model;
use Illuminate\Support\Facades\Auth;
use LogicException;

/**
 * Who started a job on what, as the job asks again for the user.
 *
 * @internal
 */
final readonly class Origin
{
    private const string DIRECTORY = 'halogen-files';

    /**
     * @param  class-string<\Halogen\Resource<Model>|PanelPage>  $resource  The class that the panel lists. The owner's, for a relation manager.
     * @param  string|null  $tenant  Its route key.
     * @param  string|null  $parent  The route key of the record that a nested resource is under.
     * @param  string|null  $lens  The name of the list, where it isn't the resource's own.
     * @param  string|null  $relation  The relation manager's name.
     * @param  string|null  $owner  The route key of the manager's owner.
     */
    public function __construct(
        public string $panel,
        public int|string $user,
        public string $resource,
        public ?string $tenant,
        public ?string $parent,
        public ?string $lens,
        public ?string $relation,
        public ?string $owner,
        public string $locale,
        public string $timezone,
    ) {}

    /** @param \Halogen\Resource<Model> $resource */
    public static function of(PanelDefinition $panel, Resource $resource, CurrentTenant $tenant): self
    {
        $owner = $tenant->get();
        $placed = $resource instanceof ManagedResource ? $resource->holder : $resource;
        $parent = $placed->parentRecord();

        return new self(
            $panel->id,
            Auth::id() ?? throw new LogicException('Only a user who logged in starts a job.'),
            app(PanelResources::class)->listed($placed),
            $owner === null ? null : $panel->tenancy->keyOf($owner),
            $parent === null ? null : (string) RecordKey::of($parent->getRouteKey()),
            $resource->lens()?->name,
            $resource instanceof ManagedResource ? $resource->registered->name : null,
            $resource instanceof ManagedResource ? (string) RecordKey::of($resource->owner->getRouteKey()) : null,
            app()->getLocale(),
            Timezone::current(),
        );
    }

    public static function directoryOf(string $panel): string
    {
        return self::DIRECTORY."/{$panel}";
    }

    /** One for each user and list, so that nobody finds another's file under its name. */
    public function directory(): string
    {
        return self::directoryOf($this->panel).'/'.hash('sha256', serialize([(string) $this->user, $this->resource, $this->tenant, $this->parent, $this->lens, $this->relation, $this->owner]));
    }

    /**
     * The URL of one of the transfer's own routes.
     *
     * @param  array<string, string>  $parameters
     * @return array{string, array<string, string>}
     */
    public function route(string $slug, string $verb, array $parameters = []): array
    {
        return [
            "halogen.{$this->panel}.{$slug}.".($this->relation === null ? '' : 'relations.').$verb,
            [...array_filter(['tenant' => $this->tenant, 'parent' => $this->parent, 'owner' => $this->owner, 'relation' => $this->relation], is_string(...)), ...$parameters],
        ];
    }
}
