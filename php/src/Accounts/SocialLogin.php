<?php

declare(strict_types=1);

namespace Halogen\Accounts;

use Halogen\Http\Catalog;
use Halogen\PanelDefinition;
use Halogen\Schema\Absent;
use Halogen\Schema\SocialLoginProvider;
use Laravel\Socialite\Contracts\Provider;
use Laravel\Socialite\Facades\Socialite;
use Laravel\Socialite\One\AbstractProvider as OAuth1Provider;
use Laravel\Socialite\SocialiteManager;
use Laravel\Socialite\Two\AbstractProvider;
use LogicException;
use Symfony\Component\HttpFoundation\RedirectResponse;

/** @internal */
final readonly class SocialLogin
{
    public function __construct(private PanelDefinition $panel) {}

    /** The provider, once the application has a client for it. */
    public function find(string $name): ?SocialProvider
    {
        $provider = array_find($this->panel->accounts->socialProviders, fn (SocialProvider $provider): bool => $provider->name === $name);

        return $provider !== null && self::hasClient($provider) ? $provider : null;
    }

    /** @return list<SocialLoginProvider> */
    public function buttons(): array
    {
        return array_map(fn (SocialProvider $provider): SocialLoginProvider => new SocialLoginProvider(
            $provider->label ?? self::nameOf($provider->name),
            $provider->name,
            $this->panel->url("auth/{$provider->name}/redirect"),
            $provider->icon ?? Absent::Property,
        ), array_values(array_filter($this->panel->accounts->socialProviders, self::hasClient(...))));
    }

    /** The provider's driver, which returns to the panel that asks, whatever the application's own login does. */
    public function driver(SocialProvider $provider): Provider
    {
        $manager = Socialite::getFacadeRoot();
        if ($manager instanceof SocialiteManager) {
            // A driver keeps its request and the user that it found, whom a long-lived process would hand to the next browser.
            $manager->forgetDrivers();
        }
        $driver = Socialite::driver($provider->name);
        if ($driver instanceof OAuth1Provider) {
            // It has no state to check.
            throw new LogicException("socialLogin(): Socialite's [{$provider->name}] logs in with OAuth 1. Name a driver of OAuth 2.");
        }
        if ($driver instanceof AbstractProvider) {
            $driver->redirectUrl($this->panel->url("auth/{$provider->name}/callback"))->scopes($provider->scopes);
        }

        return $driver;
    }

    public function redirect(SocialProvider $provider): RedirectResponse
    {
        $driver = $this->driver($provider);
        if ($driver instanceof AbstractProvider && $provider->parameters !== []) {
            $driver->with($provider->parameters);
        }

        return $driver->redirect();
    }

    private static function hasClient(SocialProvider $provider): bool
    {
        return filled(config("services.{$provider->name}.client_id")) && filled(config("services.{$provider->name}.client_secret"));
    }

    private static function nameOf(string $provider): string
    {
        $key = "auth.social.providers.{$provider}";
        $name = Catalog::current()->message($key);

        return $name === $key ? $provider : $name;
    }
}
