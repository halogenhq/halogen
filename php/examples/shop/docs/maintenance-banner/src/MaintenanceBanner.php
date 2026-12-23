<?php

declare(strict_types=1);

namespace Acme\MaintenanceBanner;

// #region extending/publish-a-plugin/6
use Halogen\AssetModule;
use Halogen\HookComponent;
use Halogen\Panel;
use Halogen\Plugin;
use Halogen\Schema\RenderHook;

final class MaintenanceBanner implements Plugin
{
    public static function make(): self
    {
        return new self;
    }

    public function id(): string
    {
        return 'acme-halogen-maintenance-banner';
    }

    public function schema(): int
    {
        return 1;
    }

    public function register(Panel $panel): void
    {
        $message = config()->string('acme-halogen-maintenance-banner.message');
        if ($message === '') {
            return;
        }

        $panel
            ->renderHooks([
                HookComponent::make(RenderHook::ContentBefore, 'MaintenanceBannerNotice')->props(['message' => $message]),
            ])
            ->assetModules([
                AssetModule::embedded('acme-halogen-maintenance-banner', __DIR__.'/../dist', 'maintenance-banner.js')
                    ->components(['MaintenanceBannerNotice'])
                    ->stylesheets(['maintenance-banner.css'])
                    ->schema(1),
            ]);
    }
}
// #endregion extending/publish-a-plugin/6
