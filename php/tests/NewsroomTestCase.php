<?php

declare(strict_types=1);

namespace Halogen\Tests;

use Halogen\HalogenServiceProvider;
use Halogen\Tests\Fixtures\Newsroom\Editor;
use Halogen\Tests\Fixtures\Newsroom\NewsroomPanelProvider;
use Halogen\Tests\Fixtures\Newsroom\PressPanelProvider;
use Halogen\Tests\Fixtures\Providers\AdminPanelProvider;
use Halogen\Tests\Fixtures\Providers\AppServiceProvider;
use Inertia\ServiceProvider;

/** A panel whose tenants are publications, beside one without tenants. */
abstract class NewsroomTestCase extends PanelTestCase
{
    protected function defineEnvironment($app): void
    {
        parent::defineEnvironment($app);
        config(['auth.providers.users.model' => Editor::class]);
    }

    protected function getPackageProviders($app): array
    {
        return [ServiceProvider::class, HalogenServiceProvider::class, AppServiceProvider::class, AdminPanelProvider::class, NewsroomPanelProvider::class, PressPanelProvider::class];
    }
}
