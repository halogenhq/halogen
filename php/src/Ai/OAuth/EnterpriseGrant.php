<?php

declare(strict_types=1);

namespace Halogen\Ai\OAuth;

use Halogen\Accounts\EmailVerification;
use Halogen\Events\AiClientAuthorized;
use Halogen\Events\AiGrantRefused;
use Halogen\Http\PanelAccess;
use Halogen\PanelDefinition;
use Halogen\Support\Dispatch;
use Illuminate\Contracts\Auth\Authenticatable;
use Illuminate\Contracts\Auth\MustVerifyEmail;
use Illuminate\Database\Eloquent\Model;
use Illuminate\Support\Facades\Auth;
use SensitiveParameter;

/**
 * Trades an identity provider's assertion for a token of its user, who sees no consent page. It creates no user.
 *
 * @internal
 */
final readonly class EnterpriseGrant
{
    public const string TYPE = 'urn:ietf:params:oauth:grant-type:jwt-bearer';

    public const string PROFILE = 'urn:ietf:params:oauth:grant-profile:id-jag';

    public function __construct(private PanelDefinition $panel, private Assertions $assertions, private AuthorizationServer $server, private PanelAccess $access, private EmailVerification $verification) {}

    /**
     * @return array<string, int|string> The endpoint's answer.
     *
     * @throws OAuthError
     */
    public function issue(Client $client, #[SensitiveParameter] string $jwt, ?string $ip): array
    {
        try {
            [$assertion, $user] = $this->accept($client, $jwt);
        } catch (OAuthError $refusal) {
            Dispatch::event(new AiGrantRefused($this->panel->id, Assertions::namedIssuer($jwt), $client->client_id, $refusal->getMessage(), $ip));

            throw $refusal;
        }
        $key = UserKey::of($user);
        $tokens = $this->server->issueFor($key, $client, $assertion->grant, $assertion->issuer, $this->panel->serverUrl('mcp'));
        Dispatch::event(new AiClientAuthorized($this->panel->id, $key->id, $client->client_id, $client->name, $assertion->grant->abilities(), null, $assertion->issuer, $ip));

        return $tokens;
    }

    /**
     * @return array{Assertion, Authenticatable&Model}
     *
     * @throws OAuthError
     */
    private function accept(Client $client, #[SensitiveParameter] string $jwt): array
    {
        $provider = $this->panel->programs->oauth->identityProvider ?? throw OAuthError::make('unsupported_grant_type', 'enterprise-managed authorization is off');
        $assertion = $this->assertions->accept($provider, $client, $jwt);
        $user = $this->user($assertion) ?? throw OAuthError::make('access_denied', 'the assertion\'s subject matches no user');
        if (! $this->access->admits($user) || $this->verification->holds($user)) {
            throw OAuthError::make('access_denied', 'the panel denies the assertion\'s user');
        }

        return [$assertion, $user];
    }

    /** The linked user, or the one whose verified address the provider asserts, who is linked then. */
    private function user(Assertion $assertion): (Authenticatable&Model)|null
    {
        $identity = Identity::named($this->panel, $assertion);
        $linked = Identity::query()->where($identity)->first();
        if ($linked !== null) {
            return $linked->user()->find($this->panel);
        }
        $user = $assertion->email === null ? null : Auth::createUserProvider(config()->string("auth.guards.{$this->panel->guard}.provider"))?->retrieveByCredentials(['email' => $assertion->email]);
        // A database may find `jose@` for `josé@`, which is another's address.
        if (! $user instanceof Model || ! $user instanceof MustVerifyEmail || ! $user->hasVerifiedEmail()
            || mb_strtolower($user->getEmailForVerification()) !== mb_strtolower((string) $assertion->email)) {
            return null;
        }

        return Identity::query()->createOrFirst($identity, UserKey::of($user)->columns())->user()->find($this->panel);
    }
}
