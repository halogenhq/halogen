<?php

declare(strict_types=1);

namespace Halogen\Tests;

use Halogen\HalogenServiceProvider;
use Halogen\Tests\Fixtures\Providers\AppServiceProvider;
use Halogen\Tests\Fixtures\Workshop\MechanicResource;
use Halogen\Tests\Fixtures\Workshop\RepairResource;
use Halogen\Tests\Fixtures\Workshop\RepairTable;
use Halogen\Tests\Fixtures\Workshop\WorkshopPanelProvider;
use Inertia\ServiceProvider;

/** A panel whose form holds each kind of list and editor. */
abstract class WorkshopTestCase extends PanelTestCase
{
    protected function setUp(): void
    {
        parent::setUp();
        MechanicResource::$table = RepairResource::$table = null;
        MechanicResource::$isInModals = false;
        MechanicResource::$isEdited = true;
        RepairTable::$named = null;
    }

    protected function getPackageProviders($app): array
    {
        return [ServiceProvider::class, HalogenServiceProvider::class, AppServiceProvider::class, WorkshopPanelProvider::class];
    }
}
