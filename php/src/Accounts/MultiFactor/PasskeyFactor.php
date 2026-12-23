<?php

declare(strict_types=1);

namespace Halogen\Accounts\MultiFactor;

use Halogen\Accounts\MultiFactorChallenge;
use Halogen\Http\Catalog;
use Halogen\PanelDefinition;
use Halogen\Schema\Absent;
use Halogen\Schema\RegisteredPasskey;
use Illuminate\Contracts\Auth\Authenticatable;
use Illuminate\Contracts\Auth\UserProvider;
use Illuminate\Contracts\Container\Container;
use Illuminate\Support\Facades\Cache;
use SensitiveParameter;
use Webauthn\PublicKeyCredentialDescriptor;

/**
 * A user's passkeys, by the hex of their credential IDs, and the ceremonies that add and use them. The state of a ceremony is
 * its challenge, which belongs to one user, panel and browser and goes to one answer, whether or not that passes.
 *
 * @internal
 */
final readonly class PasskeyFactor implements BuiltinFactor
{
    private const int LOCK_SECONDS = 10;

    public function __construct(private PanelDefinition $panel, private Container $container) {}

    public function id(): string
    {
        return 'passkey';
    }

    public function label(): string
    {
        return Catalog::current()->message('auth.multi_factor.passkey.label');
    }

    public function isEnabled(Authenticatable $user): bool
    {
        return FactorColumns::has($user, FactorColumns::PASSKEYS);
    }

    public function codeLength(): int
    {
        return 0;
    }

    public function sendCode(MultiFactorChallenge $challenge): bool
    {
        return false;
    }

    public function actions(): array
    {
        return [];
    }

    /** @return list<RegisteredPasskey> */
    public function registered(Authenticatable $user): array
    {
        $registered = [];
        foreach ($this->of($user) as $id => $passkey) {
            $registered[] = new RegisteredPasskey(
                createdAt: $passkey['created_at'],
                id: (string) $id,
                name: $passkey['name'],
                lastUsedAt: $passkey['last_used_at'] ?? Absent::Property,
            );
        }

        return $registered;
    }

    /** @return array<string, mixed> What the browser passes to `navigator.credentials.create`. */
    public function startRegistration(MultiFactorChallenge $challenge): array
    {
        $party = $this->party();
        $options = $party->creation($this->start($challenge->key('passkey-registration')), self::handle($challenge->user), SecondFactors::accountName($challenge->user), $this->descriptors($challenge->user));

        return ['publicKey' => $party->toBrowser($options)];
    }

    /** @return bool Whether the credential answered the ceremony and was a new one. */
    public function register(MultiFactorChallenge $challenge, string $name, #[SensitiveParameter] string $credential): bool
    {
        $started = $this->take($challenge->key('passkey-registration'));
        $party = $this->party();
        $answer = $started === null ? null : $party->read($credential);
        if ($started === null || $answer === null) {
            return false;
        }
        $record = $party->registered($answer, $party->creation($started, self::handle($challenge->user), SecondFactors::accountName($challenge->user), []));

        return $record !== null && $this->change($challenge->user, function (array $passkeys) use ($record, $name, $party): ?array {
            $id = bin2hex($record->publicKeyCredentialId);

            return isset($passkeys[$id]) || $this->holder($id) !== null ? null : [...$passkeys, $id => [
                'name' => $name,
                'created_at' => now()->toJSON(),
                'last_used_at' => null,
                'credential' => $party->store($record),
            ]];
        });
    }

    /** @return bool Whether the user had it. */
    public function remove(Authenticatable $user, string $id): bool
    {
        return $this->change($user, fn (array $passkeys): ?array => isset($passkeys[$id]) ? array_diff_key($passkeys, [$id => true]) : null);
    }

    /** @return array<string, mixed> What the browser passes to `navigator.credentials.get` at the user's challenge. */
    public function startAssertion(MultiFactorChallenge $challenge): array
    {
        $party = $this->party();

        return ['publicKey' => $party->toBrowser($party->request($this->start($challenge->key('passkey-assertion')), $this->descriptors($challenge->user)))];
    }

    public function verify(MultiFactorChallenge $challenge, #[SensitiveParameter] string $answer): bool
    {
        $started = $this->take($challenge->key('passkey-assertion'));

        return $started !== null && $this->spend($challenge->user, $started, $answer, isKnown: true);
    }

    /** @return array<string, mixed> The options that let a device offer any passkey of the application, in the login field's autofill too. */
    public function startLogin(string $session): array
    {
        $party = $this->party();

        return ['publicKey' => $party->toBrowser($party->request($this->start($this->loginKey($session)), [])), 'mediation' => 'conditional'];
    }

    /** The user whose passkey answered the browser's login ceremony. */
    public function login(string $session, #[SensitiveParameter] string $assertion, UserProvider $users): ?Authenticatable
    {
        $started = $this->take($this->loginKey($session));
        $answer = $started === null ? null : $this->party()->read($assertion);
        $found = $answer === null ? null : $this->holder(bin2hex($answer->rawId));
        // Read again through the provider, whose own conditions a passkey doesn't go around.
        $user = $found === null ? null : $users->retrieveById($found->getAuthIdentifier());

        return $started !== null && $user !== null && $this->spend($user, $started, $assertion, isKnown: false) ? $user : null;
    }

    // Checked against the passkeys of the locked row, so that of two answers with one counter, one passes.
    private function spend(Authenticatable $user, string $started, #[SensitiveParameter] string $assertion, bool $isKnown): bool
    {
        $party = $this->party();
        $answer = $party->read($assertion);

        return $answer !== null && $this->change($user, function (array $passkeys) use ($party, $answer, $started, $isKnown): ?array {
            $id = bin2hex($answer->rawId);
            if (! isset($passkeys[$id])) {
                return null;
            }
            $record = $party->stored($passkeys[$id]['credential']);
            $used = $party->asserted($answer, $record, $party->request($started, []), $isKnown ? $record->userHandle : null);

            return $used === null ? null : [...$passkeys, $id => [...$passkeys[$id], 'last_used_at' => now()->toJSON(), 'credential' => $party->store($used)]];
        });
    }

    /** The user who has the passkey, whichever they are. */
    private function holder(string $id): ?Authenticatable
    {
        $provider = config("auth.guards.{$this->panel->guard}.provider");
        $model = is_string($provider) ? config("auth.providers.{$provider}.model") : null;
        if (! is_string($model) || ! is_a($model, Authenticatable::class, true)) {
            return null;
        }
        $user = FactorColumns::model(new $model)->newQueryWithoutScopes()->whereNotNull(FactorColumns::PASSKEYS."->{$id}")->first();

        return $user instanceof Authenticatable ? $user : null;
    }

    /** @return array<string, array{name: string, created_at: string, last_used_at: string|null, credential: array<mixed>}> */
    private function of(Authenticatable $user): array
    {
        /** @var array<string, array{name: string, created_at: string, last_used_at: string|null, credential: array<mixed>}> */
        return FactorColumns::list($user, FactorColumns::PASSKEYS);
    }

    /** @param callable(array<string, array{name: string, created_at: string, last_used_at: string|null, credential: array<mixed>}>): ?array<string, mixed> $change The passkeys after it, or null for none to save. */
    private function change(Authenticatable $user, callable $change): bool
    {
        return FactorColumns::change($user, function (Authenticatable $held) use ($change): bool {
            $passkeys = $change($this->of($held));
            FactorColumns::model($held)->forceFill([FactorColumns::PASSKEYS => $passkeys === [] ? null : $passkeys]);

            return $passkeys !== null;
        });
    }

    /** @return list<PublicKeyCredentialDescriptor> */
    private function descriptors(Authenticatable $user): array
    {
        $party = $this->party();

        return array_values(array_map(fn (array $passkey): PublicKeyCredentialDescriptor => $party->stored($passkey['credential'])->getPublicKeyCredentialDescriptor(), $this->of($user)));
    }

    /** @return string The ceremony's challenge. */
    private function start(string $key): string
    {
        $challenge = random_bytes(32);
        Cache::put($key, bin2hex($challenge), RelyingParty::CEREMONY_SECONDS);

        return $challenge;
    }

    private function take(string $key): ?string
    {
        $held = Cache::lock("{$key}:lock", self::LOCK_SECONDS)->block(self::LOCK_SECONDS, fn (): mixed => Cache::pull($key));

        return is_string($held) ? (string) hex2bin($held) : null;
    }

    private function loginKey(string $session): string
    {
        return 'halogen-passkey-login:'.hash('sha256', "{$this->panel->id}|{$session}");
    }

    /**
     * What a device keeps the user's passkey under, one for each of its users. It is text, since some devices mangle bytes, and
     * names the table, since users of two kinds may have one ID.
     */
    private static function handle(Authenticatable $user): string
    {
        $model = FactorColumns::model($user);

        return hash('sha256', $model->getTable()."\0".json_encode($model->getKey()));
    }

    // Its package is a suggested one, which no other factor needs.
    private function party(): RelyingParty
    {
        return $this->container->make(RelyingParty::class);
    }
}
