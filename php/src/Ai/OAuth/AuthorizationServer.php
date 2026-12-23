<?php

declare(strict_types=1);

namespace Halogen\Ai\OAuth;

use Halogen\Ai\Grant;
use Halogen\Ai\OAuthServer;
use Halogen\Ai\Server;
use Halogen\Events\AiClientAuthorized;
use Halogen\Events\AiScopeElevated;
use Halogen\PanelDefinition;
use Halogen\Support\Dispatch;
use Illuminate\Database\Eloquent\Builder;
use Illuminate\Database\Eloquent\Collection;
use Illuminate\Support\Facades\Date;
use Illuminate\Support\Facades\DB;
use LogicException;
use SensitiveParameter;

/**
 * The codes and the tokens of a panel's clients, and what its users let them do.
 *
 * A token stands on the user's consent to its server. It is stored first and checked against the consent after, which a
 * revocation deletes before it revokes the tokens, so none that was issued meanwhile stays active.
 *
 * @internal
 */
final readonly class AuthorizationServer
{
    private const int ACCESS_MINUTES = 60;

    private const int REFRESH_DAYS = 30;

    private const int CODE_MINUTES = 5;

    public function __construct(private PanelDefinition $panel, private ClientDocuments $documents, private Doors $doors) {}

    /**
     * The client of the ID, reading the metadata document at a URL.
     *
     * @throws OAuthError
     */
    public function client(string $clientId): Client
    {
        return ClientDocuments::isUrl($clientId)
            ? $this->save([...$this->documents->read($clientId), 'client_id' => $clientId, 'is_registered' => false])
            : $this->knownClient($clientId);
    }

    /**
     * The stored client, whose metadata document isn't read again.
     *
     * @throws OAuthError
     */
    public function knownClient(string $clientId): Client
    {
        $client = Client::query()->where('client_hash', Secret::hash($clientId))->first();

        return $client === null || $client->is_registered && ! $this->settings()->registersClients ? throw OAuthError::client('the client is unknown') : $client;
    }

    /** @param array{client_id: string, name: string, client_uri: string|null, logo_uri: string|null, redirect_uris: non-empty-list<string>, is_registered: bool} $client */
    public function save(array $client): Client
    {
        return Client::query()->updateOrCreate(['client_hash' => Secret::hash($client['client_id'])], $client);
    }

    /** What the user themselves let the client do at the server. An identity provider's grant isn't theirs, so the page still asks them. */
    public function consent(UserKey $user, Client $client, Server $server): ?Grant
    {
        return $this->consents($user)->whereBelongsTo($client)->where('server', $server)->whereNull('issuer')->first()?->grant();
    }

    /** @return list<Grant> What the user themselves let the client do at each server. */
    public function granted(UserKey $user, Client $client): array
    {
        return array_values($this->consents($user)->whereBelongsTo($client)->whereNull('issuer')->get()->map(fn (Consent $consent): Grant => $consent->grant())->all());
    }

    /** @return Collection<int, Consent> With their clients, the newest first. */
    public function connections(UserKey $user): Collection
    {
        return $this->consents($user)->with('client')->latest()->latest('id')->get();
    }

    /** Keeps the user's answer over what they allowed before. */
    public function allow(UserKey $user, Client $client, Server $server, Grant $answer): void
    {
        $stored = $this->consents($user)->whereBelongsTo($client)->where('server', $server)->first();
        $earlier = $stored?->issuer === null ? $stored?->grant() : null;
        if ($earlier === null) {
            $this->keep($user, $client, $server, $answer, null);
            $this->endPast($user, $client, $stored?->grant(), $answer);
            Dispatch::event(new AiClientAuthorized($this->panel->id, $user->id, $client->client_id, $client->name, $answer->abilities(), $answer->tenants, null, request()->ip()));

            return;
        }
        $added = $answer->beyond($earlier);
        $widens = ! $answer->reachesNoFurther($earlier);
        // An answer for further tenants drops the earlier scopes, which its page didn't show, rather than take them there.
        $consent = $widens ? $answer : $answer->with($earlier);
        $this->keep($user, $client, $server, $consent, null);
        $this->endPast($user, $client, $earlier, $consent);
        if (! $added->isEmpty()) {
            Dispatch::event(new AiScopeElevated($this->panel->id, $user->id, $client->client_id, $client->name, $added->abilities(), $added->tenants, request()->ip()));
        }
    }

    /** Ends the client's tokens where they may do what the user just took from it, a scope or a tenant. */
    private function endPast(UserKey $user, Client $client, ?Grant $earlier, Grant $consent): void
    {
        if ($earlier !== null && ! $earlier->isWithin($consent)) {
            $this->tokens($user, $client)->update(['revoked_at' => Date::now()]);
        }
    }

    /** Whether the client had access. Its tokens stop at their next request. */
    public function disconnect(UserKey $user, string $id): ?Client
    {
        $client = Client::query()->find($id);
        if ($client === null || $this->consents($user)->whereBelongsTo($client)->delete() === 0) {
            return null;
        }
        $this->tokens($user, $client)->update(['revoked_at' => Date::now()]);
        Code::query()->where('panel', $this->panel->id)->where($user->columns())->where('oauth_client_id', $client->id)->delete();

        return $client;
    }

    public function issueCode(UserKey $user, Client $client, AuthorizationRequest $asked, Grant $grant): string
    {
        $secret = Secret::make();
        Code::query()->create([
            'panel' => $this->panel->id,
            ...$user->columns(),
            'oauth_client_id' => $client->id,
            'resource' => $asked->resource,
            ...Code::columns($grant),
            'code_hash' => Secret::hash($secret),
            'redirect_uri' => $asked->redirectUri,
            'code_challenge' => $asked->codeChallenge,
            'expires_at' => Date::now()->addMinutes(self::CODE_MINUTES),
        ]);

        return $secret;
    }

    /**
     * The code is spent before its checks, so a failed exchange uses it up. One that comes again ends the tokens that it gave.
     *
     * @return array<string, int|string> The endpoint's answer.
     *
     * @throws OAuthError
     */
    public function exchange(Client $client, #[SensitiveParameter] string $secret, string $redirectUri, #[SensitiveParameter] string $verifier, string $resource): array
    {
        $hash = Secret::hash($secret);
        $code = Code::query()->where('code_hash', $hash)->where('panel', $this->panel->id)->first();
        // In one transaction, so that the loser of two requests, whose delete finds no row, finds the winner's token.
        $minted = $code === null ? null : DB::transaction(fn (): array|OAuthError|null => Code::query()->whereKey($code->id)->delete() === 0 ? null : match (true) {
            $code->oauth_client_id !== $client->id => OAuthError::grant('the code was issued to another client'),
            ! $code->expires_at->isFuture() => OAuthError::grant('the code expired'),
            $code->redirect_uri !== $redirectUri => OAuthError::grant('the redirect URI isn\'t the authorization request\'s'),
            ! AuthorizationRequest::verifies($code->code_challenge, $verifier) => OAuthError::grant('the code verifier doesn\'t match the code challenge'),
            $code->resource !== $resource => OAuthError::target('the resource isn\'t the authorization request\'s'),
            default => $this->mint($code->user(), $client, $code->grant(), $resource, code: $hash),
        });
        if ($minted === null) {
            Token::query()->where('panel', $this->panel->id)->where('code_hash', $hash)->whereNull('revoked_at')->update(['revoked_at' => Date::now()]);

            throw OAuthError::grant('the code is invalid or was used');
        }

        return $minted instanceof OAuthError ? throw $minted : $this->held($minted[0], $client, $minted[1]);
    }

    /**
     * Trades the refresh token for new tokens, of all that it had or of a part. One that is used again revokes every token
     * that the client holds of its user.
     *
     * @return array<string, int|string>
     *
     * @throws OAuthError
     */
    public function refresh(Client $client, #[SensitiveParameter] string $secret, ?Grant $scope, string $resource): array
    {
        $token = Token::query()->where('refresh_hash', Secret::hash($secret))->where('panel', $this->panel->id)->first();
        match (true) {
            $token === null => throw OAuthError::grant('the refresh token is invalid'),
            $token->oauth_client_id !== $client->id => throw OAuthError::grant('the refresh token was issued to another client'),
            $token->revoked_at !== null => throw $this->replayed($token, $client),
            $token->refresh_expires_at === null || ! $token->refresh_expires_at->isFuture() => throw OAuthError::grant('the refresh token expired'),
            $resource !== '' && $resource !== $token->resource => throw OAuthError::target('the resource isn\'t the refresh token\'s'),
            default => null,
        };
        $grant = $token->grant();
        // A request names scopes alone, so it works where the user let the client work.
        $narrower = $scope?->inTenants($grant->tenants);
        if ($narrower !== null && ! $narrower->isWithin($grant)) {
            throw OAuthError::make('invalid_scope', 'a refresh can\'t widen the grant');
        }
        OAuthLimits::hit($token);
        // In one transaction, so that the loser of two refreshes, which revokes the client's tokens, finds the winner's.
        $minted = DB::transaction(fn (): ?array => Token::query()->whereKey($token->id)->whereNull('revoked_at')->update(['revoked_at' => Date::now()]) === 0
            ? null
            : $this->mint($token->user(), $client, $narrower ?? $grant, $token->resource, code: $token->code_hash));

        return $minted === null ? throw $this->replayed($token, $client) : $this->held($minted[0], $client, $minted[1]);
    }

    /** Ends the client's own access or refresh token (RFC 7009). Any other is no error. */
    public function revoke(Client $client, #[SensitiveParameter] string $secret): void
    {
        Token::query()->where('panel', $this->panel->id)->where('oauth_client_id', $client->id)->whereNull('revoked_at')
            ->where(fn (Builder $query): Builder => $query->where('token_hash', Secret::hash($secret))->orWhere('refresh_hash', Secret::hash($secret)))
            ->update(['revoked_at' => Date::now()]);
    }

    /** @param list<string> $resources The URLs that the token may be for. */
    public function authenticate(#[SensitiveParameter] string $bearer, array $resources): ?Token
    {
        if (! Secret::isOne($bearer)) {
            return null;
        }
        $token = Token::query()->with('client')->where('token_hash', Secret::hash($bearer))->first();

        return $token !== null && $token->client !== null && $token->panel === $this->panel->id && in_array($token->resource, $resources, true) && $token->revoked_at === null && $token->expires_at->isFuture()
            && ($this->settings()->registersClients || ! $token->client->is_registered) ? $token : null;
    }

    /** Deletes what expired or was revoked over a day ago, of every panel. */
    public static function prune(): int
    {
        $before = Date::now()->subDay();

        return Code::query()->where('expires_at', '<', $before)->toBase()->delete() + Token::query()
            ->where('revoked_at', '<', $before)
            ->orWhere(fn (Builder $query): Builder => $query->where('expires_at', '<', $before)->where(fn (Builder $query): Builder => $query->whereNull('refresh_expires_at')->orWhere('refresh_expires_at', '<', $before)))
            ->toBase()->delete();
    }

    public function keep(UserKey $user, Client $client, Server $server, Grant $grant, ?string $issuer): void
    {
        Consent::query()->updateOrCreate(
            ['panel' => $this->panel->id, ...$user->columns(), 'oauth_client_id' => $client->id, 'server' => $server],
            [...Consent::columns($grant), 'issuer' => $issuer],
        );
    }

    /**
     * A token that the identity provider gives, without a refresh token, so that the provider is asked again each hour.
     *
     * @return array<string, int|string>
     *
     * @throws OAuthError
     */
    public function issueFor(UserKey $user, Client $client, Grant $grant, string $issuer, string $resource): array
    {
        $own = $this->consent($user, $client, Server::Mcp);
        if ($own === null) {
            $earlier = $this->consents($user)->whereBelongsTo($client)->where('server', Server::Mcp)->first()?->grant();
            $this->keep($user, $client, Server::Mcp, $grant, $issuer);
            $this->endPast($user, $client, $earlier, $grant);
        }
        // The tenants that the user limited the client to hold, whoever grants it access.
        [$token, $answer] = $this->mint($user, $client, $own === null ? $grant : $grant->inTenants($own->tenants), $resource, isRefreshed: false);

        return $this->held($token, $client, $answer);
    }

    /** @return array{Token, array<string, int|string>} */
    private function mint(UserKey $user, Client $client, Grant $grant, string $resource, bool $isRefreshed = true, ?string $code = null): array
    {
        [$access, $refresh] = [Secret::make(), Secret::make()];
        $token = Token::query()->create([
            'panel' => $this->panel->id,
            ...$user->columns(),
            'oauth_client_id' => $client->id,
            'resource' => $resource,
            ...Token::columns($grant),
            'token_hash' => Secret::hash($access),
            'refresh_hash' => $isRefreshed ? Secret::hash($refresh) : null,
            'code_hash' => $code,
            'expires_at' => Date::now()->addMinutes(self::ACCESS_MINUTES),
            'refresh_expires_at' => $isRefreshed ? Date::now()->addDays(self::REFRESH_DAYS) : null,
        ]);

        return [$token, [
            'access_token' => $access,
            'token_type' => 'Bearer',
            'expires_in' => self::ACCESS_MINUTES * 60,
            ...($isRefreshed ? ['refresh_token' => $refresh] : []),
            'scope' => implode(' ', $grant->abilities()),
        ]];
    }

    /**
     * Stored already, so a revocation that came meanwhile either revoked the token or left it without a consent.
     *
     * @param  array<string, int|string>  $answer
     * @return array<string, int|string>
     */
    private function held(Token $token, Client $client, array $answer): array
    {
        $server = $this->doors->serverOf($token->resource);
        $consent = $server === null ? null : $this->consents($token->user())->whereBelongsTo($client)->where('server', $server)->first();
        // An identity provider's word on the scopes stands beside the user's own consent, which keeps the tenants.
        $isWithin = $consent !== null && ($token->refresh_hash === null ? $token->grant()->reachesNoFurther($consent->grant()) : $token->grant()->isWithin($consent->grant()));
        if ($isWithin) {
            return $answer;
        }
        Token::query()->whereKey($token->id)->update(['revoked_at' => Date::now()]);

        throw OAuthError::grant('the user revoked the client\'s access or limited it further');
    }

    private function replayed(Token $token, Client $client): OAuthError
    {
        $this->tokens($token->user(), $client)->update(['revoked_at' => Date::now()]);

        return OAuthError::grant('the refresh token was used already');
    }

    /** @return Builder<Consent> */
    private function consents(UserKey $user): Builder
    {
        return Consent::query()->where('panel', $this->panel->id)->where($user->columns());
    }

    /** @return Builder<Token> Those that aren't revoked. */
    private function tokens(UserKey $user, Client $client): Builder
    {
        return Token::query()->where('panel', $this->panel->id)->where($user->columns())->where('oauth_client_id', $client->id)->whereNull('revoked_at');
    }

    private function settings(): OAuthServer
    {
        return $this->panel->programs->oauth ?? throw new LogicException("The [{$this->panel->id}] panel has no authorization server: add `oauth()` to it.");
    }
}
