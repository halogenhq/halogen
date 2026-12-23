<?php

declare(strict_types=1);

namespace Acme\Announcements;

// #region extending/publish-a-plugin/7
use Halogen\Panel;
use Halogen\Plugin;

final class Announcements implements Plugin
{
    public static function make(): self
    {
        return new self;
    }

    public function id(): string
    {
        return 'announcements';
    }

    public function schema(): int
    {
        return 1;
    }

    public function register(Panel $panel): void
    {
        $panel->resources([AnnouncementResource::class]);
    }
}
// #endregion extending/publish-a-plugin/7
