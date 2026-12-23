<?php

declare(strict_types=1);

namespace Halogen\Accounts\MultiFactor;

use Halogen\Accounts\PasswordConfirmation;
use Halogen\PanelDefinition;
use Halogen\Schema\Absent;
use Halogen\Schema\AppAuthenticationState;
use Halogen\Schema\EmailAuthenticationState;
use Halogen\Schema\MultiFactorAuthenticationProviderState;
use Halogen\Schema\MultiFactorAuthenticationState;
use Illuminate\Contracts\Auth\Authenticatable;

/**
 * What the profile shows of a user's second factors: which are on, and never what they hold.
 *
 * @internal
 */
final readonly class FactorState
{
    public function __construct(private PanelDefinition $panel, private SecondFactors $factors, private PasswordConfirmation $confirmation, private ProviderActions $actions) {}

    public function of(Authenticatable $user): MultiFactorAuthenticationState
    {
        $settings = $this->panel->accounts->multiFactor?->app;
        $app = $this->factors->app();
        $email = $this->factors->find('email');

        return new MultiFactorAuthenticationState(
            confirmUrl: $this->confirmation->url(),
            isRequired: $this->factors->isRequired($user),
            app: $app === null || $settings === null ? Absent::Property : new AppAuthenticationState(
                canRegenerateRecoveryCodes: $settings->isRecoverable && $settings->regeneratesRecoveryCodes,
                codeLength: $app->codeLength(),
                isEnabled: $app->isEnabled($user),
                isRecoverable: $settings->isRecoverable,
                recoveryCodesRemaining: $app->recoveryCodesLeft($user),
            ),
            email: $email === null ? Absent::Property : new EmailAuthenticationState($email->codeLength(), $email->isEnabled($user)),
            passkeys: $this->factors->passkeys()?->registered($user) ?? Absent::Property,
            providers: $this->providers($user) ?: Absent::Property,
        );
    }

    /** @return list<MultiFactorAuthenticationProviderState> */
    private function providers(Authenticatable $user): array
    {
        $states = [];
        foreach ($this->factors->all() as $id => $provider) {
            if ($provider instanceof BuiltinFactor) {
                continue;
            }
            $states[] = new MultiFactorAuthenticationProviderState($id, $provider->isEnabled($user), $provider->label(), $this->actions->of($provider) ?: Absent::Property);
        }

        return $states;
    }
}
