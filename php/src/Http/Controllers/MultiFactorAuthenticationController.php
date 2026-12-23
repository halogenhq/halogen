<?php

declare(strict_types=1);

namespace Halogen\Http\Controllers;

use Halogen\Accounts\LoginFlow;
use Halogen\Accounts\MultiFactor\AppFactor;
use Halogen\Accounts\MultiFactor\EmailFactor;
use Halogen\Accounts\MultiFactor\FactorAnswer;
use Halogen\Accounts\MultiFactor\FactorState;
use Halogen\Accounts\MultiFactor\FactorThrottle;
use Halogen\Accounts\MultiFactor\PasskeyFactor;
use Halogen\Accounts\MultiFactor\SecondFactors;
use Halogen\Accounts\MultiFactor\SecondFactorSession;
use Halogen\Events\RecoveryCodesRegenerated;
use Halogen\Events\SecondFactorChanged;
use Halogen\Http\Catalog;
use Halogen\Http\PanelValidator;
use Halogen\Icons\IconDrawings;
use Halogen\Notification;
use Halogen\PanelDefinition;
use Halogen\Schema\AppAuthenticationSecret;
use Halogen\Schema\PageComponent;
use Halogen\Schema\Status;
use Halogen\Support\Dispatch;
use Illuminate\Auth\Access\AuthorizationException;
use Illuminate\Contracts\Auth\Authenticatable;
use Illuminate\Http\JsonResponse;
use Illuminate\Http\RedirectResponse;
use Illuminate\Http\Request;
use Illuminate\Support\Facades\Auth;
use Illuminate\Support\Facades\Cache;
use Illuminate\Support\Facades\Crypt;
use Illuminate\Support\Str;
use Illuminate\Validation\ValidationException;
use Inertia\Inertia;
use Inertia\Response;

/**
 * What the profile and the set-up page do to a user's second factors. Each asks for a recent confirmation first.
 *
 * @internal
 */
final readonly class MultiFactorAuthenticationController
{
    private const int SET_UP_SECONDS = 600;

    public function __construct(private PanelDefinition $panel, private SecondFactors $factors, private SecondFactorSession $session, private FactorThrottle $throttle) {}

    public function show(Request $request, FactorState $state, LoginFlow $flow): Response
    {
        $user = $this->user();
        $held = $state->of($user);

        return Inertia::render(PageComponent::AuthSetUpRequiredMultiFactorAuthentication->value, [
            'multiFactorAuthentication' => $held,
            'continueUrl' => $this->factors->isEnabled($user) ? $flow->next($request) : null,
            ...(($icons = IconDrawings::in($held)) === null ? [] : ['iconNodes' => $icons]),
        ]);
    }

    public function createApp(Request $request, AppFactor $app): JsonResponse
    {
        $user = $this->user();
        abort_if($app->isEnabled($user), 409);
        $secret = $app->newSecret($user);
        // The page asks for it by itself, and such a request writes no session.
        Cache::put($this->setUpKey($request), Crypt::encryptString($secret['secret']), self::SET_UP_SECONDS);

        return self::unkept(response()->json(new AppAuthenticationSecret($secret['secret'], $secret['url'])));
    }

    public function storeApp(Request $request, AppFactor $app): RedirectResponse
    {
        $user = $this->user();
        abort_if($app->isEnabled($user), 409);
        $answer = FactorAnswer::from($request);
        $this->throttle->count($user);
        $held = Cache::get($this->setUpKey($request));
        if (! is_string($held)) {
            throw $this->invalid('auth.multi_factor.app.expired');
        }
        $codes = $app->enable($user, Crypt::decryptString($held), $answer->code) ?? throw $this->invalid();
        Cache::forget($this->setUpKey($request));
        if ($codes !== []) {
            Inertia::flash('recoveryCodes', $codes);
        }

        return $this->changed($request, 'app', true, 'auth.multi_factor.app.enabled');
    }

    public function destroyApp(Request $request, AppFactor $app): RedirectResponse
    {
        if (! $app->isEnabled($this->user())) {
            return $this->back();
        }
        $app->disable($this->user());

        return $this->changed($request, 'app', false, 'auth.multi_factor.app.disabled');
    }

    public function storeRecoveryCodes(Request $request, AppFactor $app): RedirectResponse
    {
        $settings = $this->panel->accounts->multiFactor?->app;
        abort_unless($settings?->isRecoverable && $settings->regeneratesRecoveryCodes && $app->isEnabled($this->user()), 403);
        Inertia::flash('recoveryCodes', $app->regenerateRecoveryCodes($this->user()));
        Dispatch::event(new RecoveryCodesRegenerated($this->panel->id, Auth::id(), $request->ip()));

        return $this->told('auth.multi_factor.recovery_codes.regenerated');
    }

    public function sendEmailCode(Request $request, EmailFactor $email): RedirectResponse
    {
        if ($email->isEnabled($this->user())) {
            return $this->back();
        }
        $this->factors->sendCode($request, $this->user(), $email);

        return $this->back();
    }

    public function storeEmail(Request $request, EmailFactor $email): RedirectResponse
    {
        $user = $this->user();
        if ($email->isEnabled($user)) {
            return $this->back();
        }
        $answer = FactorAnswer::from($request);
        $this->throttle->count($user);
        if (! $email->verify($this->factors->challenge($request, $user), $answer->code)) {
            throw $this->invalid();
        }
        $email->save($user, true);

        return $this->changed($request, 'email', true, 'auth.multi_factor.email.enabled');
    }

    public function destroyEmail(Request $request, EmailFactor $email): RedirectResponse
    {
        if (! $email->isEnabled($this->user())) {
            return $this->back();
        }
        $email->save($this->user(), false);

        return $this->changed($request, 'email', false, 'auth.multi_factor.email.disabled');
    }

    public function createPasskey(Request $request, PasskeyFactor $passkeys): JsonResponse
    {
        return self::unkept(response()->json($passkeys->startRegistration($this->factors->challenge($request, $this->user()))));
    }

    public function storePasskey(Request $request, PasskeyFactor $passkeys, PanelValidator $validator): RedirectResponse
    {
        /** @var array{name: string, credential: string} $input */
        $input = $validator->make($request->request->all(), ['name' => 'required|string|max:255', 'credential' => 'required|string'], attributes: [
            'name' => Str::lcfirst(Catalog::current()->message('auth.multi_factor.passkey.name')),
        ])->validate();
        $this->throttle->count($this->user());
        if (! $passkeys->register($this->factors->challenge($request, $this->user()), trim($input['name']), $input['credential'])) {
            throw $this->invalid('auth.multi_factor.passkey.invalid', 'credential');
        }

        return $this->changed($request, 'passkey', true, 'auth.multi_factor.passkey.registered');
    }

    public function destroyPasskey(Request $request, PasskeyFactor $passkeys, string $passkey): RedirectResponse
    {
        abort_unless($passkeys->remove($this->user(), $passkey), 404);

        return $this->changed($request, 'passkey', false, 'auth.multi_factor.passkey.removed');
    }

    private function user(): Authenticatable
    {
        return Auth::user() ?? throw new AuthorizationException;
    }

    private function setUpKey(Request $request): string
    {
        return $this->factors->challenge($request, $this->user())->key('app-set-up');
    }

    private function invalid(string $message = 'auth.multi_factor.challenge.invalid', string $field = 'code'): ValidationException
    {
        return ValidationException::withMessages([$field => Catalog::current()->message($message)]);
    }

    private function changed(Request $request, string $factor, bool $isEnabled, string $message): RedirectResponse
    {
        if ($isEnabled) {
            // Who just turned it on has it at hand.
            $this->session->pass($request, $this->user());
        }
        Dispatch::event(new SecondFactorChanged($this->panel->id, Auth::id(), $factor, $isEnabled, $request->ip()));

        return $this->told($message);
    }

    private function told(string $message): RedirectResponse
    {
        Notification::make(Catalog::current()->message($message))->status(Status::Success)->send();

        return $this->back();
    }

    private function back(): RedirectResponse
    {
        return redirect()->back(fallback: $this->panel->url());
    }

    private static function unkept(JsonResponse $response): JsonResponse
    {
        return $response->header('Cache-Control', 'no-store');
    }
}
