<?php

declare(strict_types=1);

namespace Halogen\Tags;

use Halogen\AssetModule;
use Halogen\Panel;
use Halogen\Plugin;
use Halogen\Tenancy\CurrentTenant;

/** Spatie's tags: the field of `Tags`, and in a panel with tenants, whose tags each type is. */
final class TagsPlugin implements Plugin
{
    /** @internal */
    public const string COMPONENT = 'SpatieTagsInput';

    /** @var list<string> */
    private array $sharedTypes = [];

    private bool $sharesUntyped = false;

    public static function make(): self
    {
        return new self;
    }

    /** Keeps one set of the tags of each type for every tenant, such as `language`, where each has its own by default. */
    public function sharedTypes(string ...$types): self
    {
        $this->sharedTypes = [...$this->sharedTypes, ...array_values($types)];

        return $this;
    }

    /** Keeps one set of the tags without a type for every tenant. */
    public function sharedUntyped(): self
    {
        $this->sharesUntyped = true;

        return $this;
    }

    public function id(): string
    {
        return 'tags';
    }

    public function schema(): int
    {
        return 1;
    }

    public function register(Panel $panel): void
    {
        $panel->assetModules([
            AssetModule::embedded('tags', __DIR__.'/../dist', 'halogen-tags.js')->schema(1)
                ->components([self::COMPONENT])
                ->stylesheets(['halogen-tags.css']),
        ]);
    }

    /**
     * The type that Spatie's table keeps the tags under. It has no column for a tenant, so the type names it, as in
     * `topic:publication:3`.
     *
     * @internal
     */
    public function stored(?string $type): ?string
    {
        $tenant = app(CurrentTenant::class)->get();
        if ($tenant === null || ($type === null ? $this->sharesUntyped : in_array($type, $this->sharedTypes, true))) {
            return $type;
        }
        $key = $tenant->getKey();

        return ltrim("{$type}:{$tenant->getMorphClass()}:".(is_scalar($key) ? $key : ''), ':');
    }
}
