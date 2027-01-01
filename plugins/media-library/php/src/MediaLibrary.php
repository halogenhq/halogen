<?php

declare(strict_types=1);

namespace Halogen\MediaLibrary;

use Halogen\AssetModule;
use Halogen\Cluster;
use Halogen\Panel;
use Halogen\PanelInfo;
use Halogen\Plugin;
use LogicException;

/**
 * Spatie's media library: the field, the column and the entry of `MediaCollection`, and the Media page, which lists every media for
 * those whom the policy of Spatie's `Media` lets.
 */
final class MediaLibrary implements Plugin
{
    /** @internal */
    public const string UPLOAD = 'MediaUpload';

    /** @var class-string<Cluster>|null */
    public private(set) ?string $cluster = null;

    public private(set) ?string $navigationGroup = null;

    public private(set) ?string $navigationLabel = null;

    public private(set) ?string $preview = null;

    private bool $hasMediaPage = true;

    private bool $isAcrossTenants = false;

    private bool $hasTenants = false;

    public static function make(): self
    {
        return new self;
    }

    /** @param class-string<Cluster> $cluster Holds the Media page. */
    public function cluster(string $cluster): self
    {
        $this->cluster = $cluster;

        return $this;
    }

    public function navigationGroup(string $label): self
    {
        $this->navigationGroup = $label;

        return $this;
    }

    /** The application's `lang` files translate it. */
    public function navigationLabel(string $label): self
    {
        $this->navigationLabel = $label;

        return $this;
    }

    /** Previews the media of the Media page with the conversion once it exists. */
    public function preview(string $conversion): self
    {
        $this->preview = $conversion;

        return $this;
    }

    /** Keeps the field, the column and the entry alone, as for a panel whose users see their own records' media only. */
    public function withoutMediaPage(): self
    {
        $this->hasMediaPage = false;

        return $this;
    }

    /**
     * Lets the Media page of a panel with tenants list every tenant's media, and a field with `existingMedia()` offer them, for
     * the application's own staff.
     */
    public function acrossTenants(): self
    {
        $this->isAcrossTenants = true;

        return $this;
    }

    public function id(): string
    {
        return 'media-library';
    }

    public function schema(): int
    {
        return 1;
    }

    public function register(Panel $panel): void
    {
        $panel->assetModules([
            AssetModule::embedded('media-library-panel', __DIR__.'/../dist', 'media-library.js')->schema(1)
                ->components([self::UPLOAD])
                ->stylesheets(['media-library.css']),
        ])->onBoot($this->boot(...));
        foreach (['disk_name', 'conversions_disk_name'] as $disk) {
            if (is_string($name = config("media-library.{$disk}"))) {
                $panel->contentSecurityPolicyDisk($name);
            }
        }
        if ($this->hasMediaPage) {
            $panel->resources([MediaResource::class]);
        }
    }

    /** @internal Whether a field may offer the media of other records, whose tenant Spatie's table doesn't say. */
    public function sharesMedia(): bool
    {
        return ! $this->hasTenants || $this->isAcrossTenants;
    }

    private function boot(PanelInfo $panel): void
    {
        $this->hasTenants = $panel->tenant !== null;
        if ($panel->tenant !== null && $this->hasMediaPage && ! $this->isAcrossTenants) {
            throw new LogicException("The [media-library] plugin of the [{$panel->id}] panel: the panel has tenants, and Spatie's table says of no media whose it is, so the Media page lists every tenant's. Call acrossTenants() where whoever opens it may see them all, or withoutMediaPage().");
        }
    }
}
