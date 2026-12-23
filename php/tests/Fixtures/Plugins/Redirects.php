<?php

declare(strict_types=1);

namespace Halogen\Tests\Fixtures\Plugins;

use Closure;
use Halogen\AssetModule;
use Halogen\Cluster;
use Halogen\Panel;
use Halogen\Plugin;

final class Redirects implements Plugin
{
    /** @var class-string<Cluster>|null */
    public private(set) ?string $cluster = null;

    /** @param (Closure(Panel): mixed)|null $also */
    public function __construct(private readonly string $id = 'redirects', private readonly int $schema = 1, private readonly ?Closure $also = null) {}

    /** @param class-string<Cluster> $cluster */
    public function cluster(string $cluster): self
    {
        $this->cluster = $cluster;

        return $this;
    }

    public function id(): string
    {
        return $this->id;
    }

    public function schema(): int
    {
        return $this->schema;
    }

    public function register(Panel $panel): void
    {
        $this->also === null
            ? $panel->pages([CheckLinkPage::class])->assetModules([
                AssetModule::embedded('redirects', __DIR__.'/dist', 'redirects.js')->schema(1)->pages(['CheckLink'])->components(['LinkField'])->stylesheets(['redirects.css']),
            ])
            : ($this->also)($panel);
    }
}
