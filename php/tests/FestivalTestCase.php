<?php

declare(strict_types=1);

namespace Halogen\Tests;

use Halogen\HalogenServiceProvider;
use Halogen\Tests\Fixtures\Festival\FestivalPanelProvider;
use Halogen\Tests\Fixtures\Festival\FestivalResource;
use Halogen\Tests\Fixtures\Providers\AppServiceProvider;
use Illuminate\Support\Facades\Storage;
use Inertia\ServiceProvider;

/** A panel whose form holds each kind of list and editor. */
abstract class FestivalTestCase extends PanelTestCase
{
    protected function setUp(): void
    {
        parent::setUp();
        Storage::fake('local');
        Storage::fake('public');
        FestivalResource::$log = [];
    }

    protected function getPackageProviders($app): array
    {
        return [ServiceProvider::class, HalogenServiceProvider::class, AppServiceProvider::class, FestivalPanelProvider::class];
    }
}
