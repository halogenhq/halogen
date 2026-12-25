<?php

declare(strict_types=1);

namespace Halogen\Tests;

use Illuminate\Foundation\Application;
use Laravel\Fortify\Features;
use Laravel\Fortify\Fortify;
use Laravel\Fortify\FortifyServiceProvider;

/** The Vault in a host whose users have Fortify's two-factor authentication too. */
abstract class FortifyTestCase extends VaultTestCase
{
    protected function setUp(): void
    {
        parent::setUp();
        Fortify::twoFactorChallengeView(fn (): string => 'The code of the application');
    }

    protected function defineEnvironment($app): void
    {
        parent::defineEnvironment($app);
        config(['fortify.features' => [Features::twoFactorAuthentication(['confirm' => true])]]);
    }

    /**
     * @param  Application  $app
     * @return list<class-string>
     */
    protected function getPackageProviders($app): array
    {
        return [...parent::getPackageProviders($app), FortifyServiceProvider::class];
    }
}
