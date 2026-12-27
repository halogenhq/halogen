<?php

declare(strict_types=1);

namespace Halogen\Tests;

use Halogen\Assistant\Assistant;
use Halogen\HalogenServiceProvider;
use Halogen\Tests\Fixtures\Bureau\BureauPanelProvider;
use Halogen\Tests\Fixtures\Models\User;
use Halogen\Tests\Fixtures\Providers\AppServiceProvider;
use Illuminate\Support\Facades\Gate;
use Illuminate\Support\Facades\Storage;
use Inertia\ServiceProvider;

/** A panel with tenants whose records and pages people discuss, and whose articles they write together. */
abstract class BureauTestCase extends RadioTestCase
{
    protected function setUp(): void
    {
        parent::setUp();
        Storage::fake('public');
        Gate::define('read-wire', fn (User $user): bool => $user->role !== 'freelancer');
        Gate::define('moderate-wire', fn (User $user): bool => $user->role === 'admin');
    }

    protected function getPackageProviders($app): array
    {
        BureauPanelProvider::$assistant = $this->assistant();

        return [ServiceProvider::class, HalogenServiceProvider::class, AppServiceProvider::class, BureauPanelProvider::class];
    }

    protected function assistant(): ?Assistant
    {
        return null;
    }
}
