<?php

declare(strict_types=1);

namespace Halogen\Tests\Fixtures\Plugins;

use Halogen\CustomPage;

final class CheckLinkPage extends CustomPage
{
    public function __construct(private readonly Redirects $plugin) {}

    public function component(): string
    {
        return 'CheckLink';
    }

    public function ability(): string
    {
        return 'open-admin';
    }

    public function cluster(): ?string
    {
        return $this->plugin->cluster;
    }
}
