<?php

declare(strict_types=1);

namespace Halogen\Ai;

use DateTimeInterface;
use Halogen\PanelDefinition;
use Halogen\Panels;
use Illuminate\Contracts\Auth\Authenticatable;
use Illuminate\Database\Eloquent\Builder;
use Illuminate\Database\Eloquent\Model;
use Illuminate\Support\Facades\Auth;
use Illuminate\Support\Facades\Date;
use Illuminate\Support\Str;
use InvalidArgumentException;
use LogicException;
use SensitiveParameter;

/** The personal access tokens of a panel's users. */
final readonly class AccessTokens
{
    // A scanner of leaked secrets knows a token by it.
    private const string PREFIX = 'halogen_';

    public function __construct(private Panels $panels) {}

    /**
     * Creates a token for one of the panel's users, as a script of a panel without a profile page needs one. Its plain text
     * is in the answer alone.
     *
     * @param  DateTimeInterface|null  $expiresAt  In 30 days, unless given. The panel's `maxTokenLifetime()` is the latest.
     */
    public function create(string $panel, Authenticatable&Model $user, string $name, Grant $grant, ?DateTimeInterface $expiresAt = null): NewAccessToken
    {
        $settings = $this->panels->get($panel)->programs;
        if (! $settings->hasTokens) {
            throw new LogicException("The [{$panel}] panel has no access tokens: add `accessTokens()` to it.");
        }
        $latest = Date::now()->addDays($settings->maxTokenLifetime);
        $expires = $expiresAt === null ? Date::now()->addDays(TokenOffer::DEFAULT_LIFETIME)->min($latest) : Date::instance($expiresAt);
        if ($expires->isPast() || $expires->isAfter($latest)) {
            throw new InvalidArgumentException("A token of the [{$panel}] panel expires within {$settings->maxTokenLifetime} days.");
        }
        $secret = Str::random(40);
        $token = new AccessToken;
        $token->forceFill([
            'panel' => $panel,
            'tokenable_type' => $user->getMorphClass(),
            'tokenable_id' => $user->getKey(),
            'name' => $name,
            'token' => hash('sha256', $secret),
            'abilities' => $grant->abilities(),
            'tenants' => $grant->tenants,
            'expires_at' => $expires,
        ])->saveOrFail();
        $plain = self::PREFIX.$token->id.$secret;

        return new NewAccessToken($plain.hash('crc32b', $plain), $token);
    }

    /**
     * Those of the user in the panel, the newest first.
     *
     * @return Builder<AccessToken>
     */
    public function of(string $panel, Authenticatable&Model $user): Builder
    {
        return AccessToken::query()
            ->where('panel', $panel)
            ->where('tokenable_type', $user->getMorphClass())
            ->where('tokenable_id', $user->getKey())
            ->latest('id');
    }

    /** Whether the user had the token. A program that holds it is refused from its next request on. */
    public function revoke(string $panel, Authenticatable&Model $user, string $id): bool
    {
        return Str::isUlid($id) && $this->of($panel, $user)->whereKey(Str::lower($id))->delete() > 0;
    }

    /**
     * The panel's program that sends the token, or null for one that is malformed, unknown, expired, revoked or another
     * panel's.
     *
     * @internal
     */
    public function authenticate(PanelDefinition $panel, #[SensitiveParameter] string $bearer): ?Program
    {
        if (! $panel->programs->hasTokens || preg_match('/^('.self::PREFIX.'([0-9a-z]{26})([A-Za-z0-9]{40}))([0-9a-f]{8})$/D', $bearer, $parts) !== 1 || ! hash_equals(hash('crc32b', $parts[1]), $parts[4]) || ! Str::isUlid($parts[2])) {
            return null;
        }
        $token = AccessToken::query()->whereKey($parts[2])->first();
        if ($token === null || ! hash_equals($token->token, hash('sha256', $parts[3])) || $token->panel !== $panel->id || $token->expires_at->isPast()) {
            return null;
        }
        $grant = Grant::parse($token->abilities, $token->tenants);
        $user = Auth::createUserProvider(config()->string("auth.guards.{$panel->guard}.provider"))?->retrieveById($token->tokenable_id);
        if ($grant === null || ! $user instanceof Model || $user->getMorphClass() !== $token->tokenable_type) {
            return null;
        }
        if ($token->last_used_at === null || $token->last_used_at->isBefore(Date::now()->subMinute())) {
            // One that is revoked meanwhile stays so.
            AccessToken::query()->whereKey($token->id)->toBase()->update(['last_used_at' => $token->freshTimestampString()]);
        }

        return new Program($user, $grant, "token:{$token->id}", $token->name);
    }
}
