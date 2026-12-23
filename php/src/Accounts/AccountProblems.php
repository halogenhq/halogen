<?php

declare(strict_types=1);

namespace Halogen\Accounts;

use Halogen\Accounts\MultiFactor\RelyingParty;
use Halogen\PanelDefinition;
use Illuminate\Contracts\Auth\CanResetPassword;
use Illuminate\Contracts\Auth\MustVerifyEmail;
use Illuminate\Database\Eloquent\Model;
use Illuminate\Notifications\Notifiable;
use Illuminate\Support\Facades\Gate;
use Illuminate\Support\Facades\Route;
use LogicException;

/** @internal */
final class AccountProblems
{
    /** @return list<string> */
    public static function of(PanelDefinition $panel): array
    {
        $accounts = $panel->accounts;
        $provider = config("auth.guards.{$panel->guard}.provider");
        $user = is_string($provider) ? config("auth.providers.{$provider}.model") : null;
        $lacks = fn (string $contract): bool => is_string($user) && ! is_a($user, $contract, true);
        $user = is_string($user) ? $user : 'The users\' model';
        $problems = [];
        if ($accounts->resetsPasswords()) {
            if ($lacks(CanResetPassword::class)) {
                $problems[] = "passwordReset(): {$user} doesn't implement ".CanResetPassword::class.'.';
            }
            try {
                PasswordResets::brokerOf($panel);
            } catch (LogicException $none) {
                $problems[] = "passwordReset(): {$none->getMessage()}";
            }
        }
        if (($accounts->resetsPasswords() || $accounts->verifiesEmail) && is_a($user, Model::class, true) && ! method_exists($user, 'routeNotificationFor')) {
            $problems[] = "passwordReset() and emailVerification() mail the user, and {$user} doesn't use ".Notifiable::class.'.';
        }
        $factors = $accounts->multiFactor;
        if ($factors !== null) {
            if (! in_array(MultiFactorAuthenticatable::class, class_exists($user) ? class_uses_recursive($user) : [], true)) {
                $problems[] = "multiFactorAuthentication(): {$user} doesn't use ".MultiFactorAuthenticatable::class.', whose columns hold the second factors.';
            }
            if ($factors->email !== null && ! method_exists($user, 'routeNotificationFor')) {
                $problems[] = "multiFactorAuthentication() mails the user a code, and {$user} doesn't use ".Notifiable::class.'.';
            }
            $problems = [...$problems, ...array_filter([$factors->hasPasskeys ? RelyingParty::problem() : null]), ...self::providers($factors)];
        }
        if ($accounts->verifiesEmail && $lacks(MustVerifyEmail::class)) {
            $problems[] = "emailVerification(): {$user} doesn't implement ".MustVerifyEmail::class.', so it would let everyone in.';
        }
        if ($accounts->login === null && ! Route::has('login')) {
            $problems[] = 'withoutLogin(): the application has no route named [login], where a guest would log in.';
        }
        if ($accounts->deletionAbility !== null && ! Gate::has($accounts->deletionAbility)) {
            $policy = Gate::getPolicyFor($user);
            if (! is_object($policy) || ! method_exists($policy, $accounts->deletionAbility)) {
                $problems[] = "accountDeletionFor(): no gate and no policy of {$user} has the ability [{$accounts->deletionAbility}].";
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
