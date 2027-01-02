<?php

declare(strict_types=1);

namespace Halogen\Accounts;

use Halogen\Accounts\MultiFactor\RelyingParty;
use Halogen\PanelDefinition;
use Halogen\Support\ConfiguredNumber;
use Illuminate\Auth\SessionGuard;
use Illuminate\Contracts\Auth\CanResetPassword;
use Illuminate\Contracts\Auth\MustVerifyEmail;
use Illuminate\Database\Eloquent\Model;
use Illuminate\Notifications\Notifiable;
use Illuminate\Support\Facades\Auth;
use Illuminate\Support\Facades\Gate;
use Illuminate\Support\Facades\Route;
use InvalidArgumentException;
use Laravel\Socialite\SocialiteManager;
use LogicException;

/** @internal */
final class AccountProblems
{
    /** @return list<string> */
    public static function of(PanelDefinition $panel): array
    {
        $accounts = $panel->accounts;
        $user = $panel->userModel();
        $lacks = fn (string $contract): bool => $user !== null && ! is_a($user, $contract, true);
        $user ??= 'The users\' model';
        $problems = self::guard($panel);
        if ($accounts->resetsPasswords()) {
            if ($lacks(CanResetPassword::class)) {
                $problems[] = "passwordReset() mails a link that {$user} can't take: implement ".CanResetPassword::class.' on it.';
            }
            try {
                PasswordResets::brokerOf($panel);
            } catch (LogicException $none) {
                $problems[] = "passwordReset(): {$none->getMessage()}";
            }
        }
        if (($accounts->resetsPasswords() || $accounts->verifiesEmail) && is_a($user, Model::class, true) && ! method_exists($user, 'routeNotificationFor')) {
            $problems[] = "passwordReset() and emailVerification() mail the user, and {$user} doesn't use ".Notifiable::class.': add the trait.';
        }
        $factors = $accounts->multiFactor;
        if ($factors !== null) {
            if (! in_array(MultiFactorAuthenticatable::class, class_exists($user) ? class_uses_recursive($user) : [], true)) {
                $problems[] = "multiFactorAuthentication(): {$user} doesn't use ".MultiFactorAuthenticatable::class.', whose columns hold the second factors.';
            }
            if ($factors->email !== null && ! method_exists($user, 'routeNotificationFor')) {
                $problems[] = "multiFactorAuthentication() mails the user a code, and {$user} doesn't use ".Notifiable::class.': add the trait.';
            }
            $problems = [...$problems, ...array_filter([$factors->hasPasskeys ? RelyingParty::problem() : null]), ...self::providers($factors)];
        }
        if ($accounts->verifiesEmail && $lacks(MustVerifyEmail::class)) {
            $problems[] = "emailVerification(): {$user} doesn't implement ".MustVerifyEmail::class.', so it would let everyone in. Implement it.';
        }
        if ($accounts->verifiesEmailChanges && $lacks(MustVerifyEmail::class)) {
            $problems[] = "emailChangeVerification(): {$user} doesn't implement ".MustVerifyEmail::class.', which marks the new address as verified. Implement it.';
        }
        if ($accounts->impersonates && $lacks(HasImpersonation::class)) {
            $problems[] = "impersonation(): {$user} doesn't implement ".HasImpersonation::class.', which says who may act as whom. Implement it.';
        }
        if ($accounts->admitsGuests && $panel->tenant !== null) {
            $problems[] = "guestAccess(): the [{$panel->id}] panel has tenants, and a guest belongs to no tenant.";
        }
        if ($accounts->socialProviders !== []) {
            $problems = [...$problems, ...self::social($accounts->socialProviders)];
            if ($lacks(HasSocialLogin::class)) {
                $problems[] = "socialLogin(): {$user} doesn't implement ".HasSocialLogin::class.', which finds the user of an account.';
            }
        }
        $lifetime = ConfiguredNumber::of('session.lifetime', 120);
        if ($accounts->idleSeconds > $lifetime * 60) {
            $problems[] = "idleTimeout(): the session ends after {$lifetime} minutes, before the limit. Raise SESSION_LIFETIME or lower the limit.";
        }
        if ($accounts->login === null && ! Route::has('login')) {
            $problems[] = 'withoutLogin(): the application has no route named [login], where a guest would log in. Name your login route so, or keep the panel\'s login page.';
        }
        if ($accounts->deletionAbility !== null && ! Gate::has($accounts->deletionAbility)) {
            $policy = Gate::getPolicyFor($user);
            if (! is_object($policy) || ! method_exists($policy, $accounts->deletionAbility)) {
                $problems[] = "accountDeletionFor(): no gate and no policy of {$user} has the ability [{$accounts->deletionAbility}].";
            }
        }

        return $problems;
    }

    /** @return list<string> What a guard that isn't Laravel's session guard leaves without a login to start, to end or to time. */
    private static function guard(PanelDefinition $panel): array
    {
        // Programs bring tokens, and take the users' provider alone from the guard.
        if ($panel->renderer === null) {
            return [];
        }
        $name = $panel->guard;
        try {
            if (config("auth.guards.{$name}.driver") === 'session' || Auth::guard($name) instanceof SessionGuard) {
                return [];
            }
        } catch (InvalidArgumentException $undefined) {
            return ["guard(): {$undefined->getMessage()}"];
        }
        $accounts = $panel->accounts;
        $problems = [];
        if (! is_string(config("auth.guards.{$name}.provider"))) {
            $problems[] = "guard(): [{$name}] names no `provider` in `config/auth.php`, which finds the user again in a queued job.";
        }
        if ($accounts->login !== null) {
            $problems[] = "guard(): the login page logs users in to Laravel's session guard, which [{$name}] isn't. Add `withoutLogin()`, which sends guests to the application's own.";
        }
        $refused = [
            'passwordReset()' => $accounts->resetsPasswords(),
            'registration()' => $accounts->registration !== null,
            'socialLogin()' => $accounts->socialProviders !== [],
            'passkeyLogin()' => $accounts->hasPasskeyLogin,
            'withoutPasswordLogin()' => ! $accounts->hasPasswordLogin,
            'impersonation()' => $accounts->impersonates,
            'idleTimeout()' => $accounts->idleSeconds !== null,
            'loginLifetime()' => $accounts->lifetimeSeconds !== null,
        ];
        foreach (array_keys($refused, true, true) as $setter) {
            $problems[] = "guard(): `{$setter}` needs Laravel's session guard, which [{$name}] isn't. Leave out one of the two.";
        }

        return $problems;
    }

    /**
     * @param  list<SocialProvider>  $providers
     * @return list<string>
     */
    private static function social(array $providers): array
    {
        $problems = class_exists(SocialiteManager::class) ? [] : ['socialLogin() needs Laravel Socialite: run `composer require laravel/socialite`.'];
        $names = array_map(fn (SocialProvider $provider): string => $provider->name, $providers);
        foreach (array_count_values($names) as $name => $count) {
            if ($count > 1) {
                $problems[] = "socialLogin() names [{$name}] twice.";
            }
            if (preg_match('/^[a-z0-9]+(-[a-z0-9]+)*$/D', (string) $name) !== 1) {
                $problems[] = "socialLogin(): [{$name}] is a part of a URL, so name the provider in kebab case.";
            }
        }

        return $problems;
    }

    /** @return list<string> */
    private static function providers(MultiFactorAuthentication $factors): array
    {
        $problems = [];
        $ids = ['app' => true, 'email' => true, 'passkey' => true, 'passkeys' => true, 'challenge' => true, 'set-up' => true];
        foreach ($factors->order as $provider) {
            if (! is_a($provider, MultiFactorAuthenticationProvider::class, true)) {
                continue;
            }
            /** @var MultiFactorAuthenticationProvider $made */
            $made = app($provider);
            $id = $made->id();
            if (isset($ids[$id]) || preg_match('/^[a-z0-9]+(-[a-z0-9]+)*$/D', $id) !== 1) {
                $problems[] = "{$provider} has the ID [{$id}], which another factor has or isn't in kebab case.";
            }
            $ids[$id] = true;
        }

        return $problems;
    }
}
