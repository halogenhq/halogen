<?php

declare(strict_types=1);

namespace Halogen\Accounts\MultiFactor;

use Halogen\Accounts\Impersonation;
use Halogen\Accounts\MultiFactorAuthenticationProvider;
use Halogen\Accounts\MultiFactorChallenge;
use Halogen\Http\Catalog;
use Halogen\Http\Failure;
use Halogen\Notification;
use Halogen\PanelDefinition;
use Halogen\Schema\MultiFactorChallengeInputCode;
use Halogen\Schema\MultiFactorChallengeInputPasskey;
use Halogen\Schema\MultiFactorChallengeProvider;
use Halogen\Schema\Status;
use Illuminate\Contracts\Auth\Access\Gate;
use Illuminate\Contracts\Auth\Authenticatable;
use Illuminate\Contracts\Container\Container;
use Illuminate\Http\Exceptions\ThrottleRequestsException;
use Illuminate\Http\Request;
use Symfony\Component\HttpKernel\Exception\TooManyRequestsHttpException;

/**
 * The second factors that the panel offers, and those that a user has. A panel without any offers none.
 *
 * @internal
 */
final class SecondFactors
{
    /** @var array<string, MultiFactorAuthenticationProvider> */
    private array $factors {
        get => $this->factors ??= $this->resolve();
    }

    public function __construct(private readonly PanelDefinition $panel, private readonly Container $container, private readonly Gate $gate, private readonly SecondFactorSession $session, private readonly Impersonation $impersonation) {}

    /** @return array<string, MultiFactorAuthenticationProvider> The panel's, by their IDs. */
    public function all(): array
    {
        return $this->factors;
    }

    public function find(string $id): ?MultiFactorAuthenticationProvider
    {
        return $this->factors[$id] ?? null;
    }

    public function app(): ?AppFactor
    {
        $app = $this->factors['app'] ?? null;

        return $app instanceof AppFactor ? $app : null;
    }

    public function passkeys(): ?PasskeyFactor
    {
        $passkeys = $this->factors['passkey'] ?? null;

        return $passkeys instanceof PasskeyFactor ? $passkeys : null;
    }

    /** @return array<string, MultiFactorAuthenticationProvider> The user's, in the panel's order. */
    public function of(Authenticatable $user): array
    {
        return array_filter($this->factors, fn (MultiFactorAuthenticationProvider $factor): bool => $factor->isEnabled($user));
    }

    public function isEnabled(Authenticatable $user): bool
    {
        return array_any($this->factors, fn (MultiFactorAuthenticationProvider $factor): bool => $factor->isEnabled($user));
    }

    /** Whether the panel sends the user to set one up when they have none. */
    public function isRequired(Authenticatable $user): bool
    {
        $settings = $this->panel->accounts->multiFactor;

        return $settings !== null && ($settings->isRequired || $settings->ability !== null && $this->gate->forUser($user)->allows($settings->ability));
    }

    /** Whether this browser still has to pass the user's challenge. */
    public function awaitsChallenge(Request $request, Authenticatable $user): bool
    {
        return $this->isEnabled($user) && ! $this->session->hasPassed($request, $user) && ! $this->impersonation->covers($request, $user);
    }

    public function awaitsSetUp(Authenticatable $user): bool
    {
        return ! $this->isEnabled($user) && $this->isRequired($user);
    }

    public function challenge(Request $request, Authenticatable $user): MultiFactorChallenge
    {
        return new MultiFactorChallenge($user, $this->panel->id, SecondFactorSession::name($request));
    }

    /**
     * Gets the factor that the page's query names ready, or the user's first. A code goes out as the page first opens on its
     * factor, and a passkey's ceremony starts on each visit, but neither does ahead of a click.
     */
    public function ask(Request $request, Authenticatable $user): AskedFactor
    {
        $own = $this->of($user);
        $offered = array_values(array_map(fn (MultiFactorAuthenticationProvider $factor): MultiFactorChallengeProvider => new MultiFactorChallengeProvider(
            $factor->id(),
            $factor instanceof PasskeyFactor ? new MultiFactorChallengeInputPasskey : new MultiFactorChallengeInputCode($factor->codeLength()),
            $factor->label(),
        ), $own));
        $asked = $request->query('provider');
        $factor = (is_string($asked) ? $own[$asked] ?? null : null) ?? array_first($own);
        if ($factor === null) {
            return new AskedFactor(null, $offered);
        }
        $id = $factor->id();
        $isPrefetched = $request->prefetch();
        if ($factor instanceof PasskeyFactor) {
            return new AskedFactor($id, $offered, passkeyOptions: $isPrefetched ? null : $factor->startAssertion($this->challenge($request, $user)));
        }
        $isSent = $this->session->isPrepared($request, $user, $id);
        if ($isSent === null && ! $isPrefetched) {
            try {
                $isSent = $factor->sendCode($this->challenge($request, $user));
            } catch (TooManyRequestsHttpException) {
                // An earlier code may still work, and the page offers another.
                $isSent = true;
            }
            $this->session->prepare($request, $user, $id, $isSent);
        }

        return new AskedFactor($id, $offered, $isSent ?? false);
    }

    /**
     * Sends the code that the user asked for.
     *
     * @return bool Whether the factor sends codes.
     *
     * @throws ThrottleRequestsException
     */
    public function sendCode(Request $request, Authenticatable $user, MultiFactorAuthenticationProvider $factor): bool
    {
        try {
            return $factor->sendCode($this->challenge($request, $user));
        } catch (TooManyRequestsHttpException $exception) {
            // The user stays on the page where they type the code, whichever way it asked.
            Failure::keepsStatus($request);
            $wait = $exception->getHeaders()['Retry-After'] ?? null;
            $seconds = is_int($wait) ? $wait : 60;
            $catalog = Catalog::current();
            $body = $catalog->message('actions.throttled.body', ['seconds' => $seconds]);
            Notification::make($catalog->message('actions.throttled.title'))->status(Status::Danger)->body($body)->send();
            throw new ThrottleRequestsException($body, headers: ['Retry-After' => $seconds]);
        }
    }

    /** Sends the user of a challenge another code. */
    public function resend(Request $request, Authenticatable $user): void
    {
        $id = FactorAnswer::from($request)->factor;
        $factor = $this->of($user)[$id] ?? abort(404);
        abort_unless($this->sendCode($request, $user, $factor), 404);
        $this->session->prepare($request, $user, $id, true);
        // A dialog tells it itself, where a flashed toast would wait for the next page.
        if (! $request->expectsJson()) {
            Notification::make(Catalog::current()->message('auth.multi_factor.challenge.code_sent'))->status(Status::Success)->send();
        }
    }

    public function verify(Request $request, Authenticatable $user, FactorAnswer $answer): bool
    {
        if ($answer->recoveryCode !== '') {
            return $this->app()?->spendRecoveryCode($user, $answer->recoveryCode) ?? false;
        }
        $own = $this->of($user);
        $factor = $answer->factor === '' ? array_first($own) : $own[$answer->factor] ?? null;

        return $factor !== null && $answer->code !== '' && $factor->verify($this->challenge($request, $user), $answer->code);
    }

    public function hasRecovery(Authenticatable $user): bool
    {
        return ($this->app()?->recoveryCodesLeft($user) ?? 0) > 0;
    }

    /** What the user's device calls the account: their address, or their ID. */
    public static function accountName(Authenticatable $user): string
    {
        $model = FactorColumns::model($user);
        $email = $model->getAttribute('email');
        $id = $user->getAuthIdentifier();

        return is_string($email) && $email !== '' ? $email : (is_scalar($id) ? (string) $id : '');
    }

    /** @return array<string, MultiFactorAuthenticationProvider> */
    private function resolve(): array
    {
        $factors = [];
        foreach ($this->panel->accounts->multiFactor->order ?? [] as $name) {
            /** @var MultiFactorAuthenticationProvider $factor */
            $factor = $this->container->make(match ($name) {
                'app' => AppFactor::class,
                'email' => EmailFactor::class,
                'passkey' => PasskeyFactor::class,
                default => $name,
            });
            $factors[$factor->id()] = $factor;
        }

        return $factors;
    }
}
