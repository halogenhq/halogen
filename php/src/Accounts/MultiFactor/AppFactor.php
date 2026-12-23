<?php

declare(strict_types=1);

namespace Halogen\Accounts\MultiFactor;

use Halogen\Accounts\AppAuthentication;
use Halogen\Accounts\MultiFactorChallenge;
use Halogen\Http\Catalog;
use Halogen\PanelDefinition;
use Illuminate\Contracts\Auth\Authenticatable;
use Illuminate\Database\Eloquent\Builder;
use Illuminate\Support\Str;
use PragmaRX\Google2FA\Google2FA;
use SensitiveParameter;

/**
 * The time-based codes of RFC 6238, and the recovery codes beside them.
 *
 * @internal
 */
final readonly class AppFactor implements BuiltinFactor
{
    public const int CODE_LENGTH = 6;

    private const int STEP_SECONDS = 30;

    // 160 bits, as RFC 4226 recommends.
    private const int SECRET_LENGTH = 32;

    private AppAuthentication $settings;

    public function __construct(private PanelDefinition $panel, private Google2FA $codes)
    {
        $this->settings = $panel->accounts->multiFactor->app ?? AppAuthentication::make();
    }

    public function id(): string
    {
        return 'app';
    }

    public function label(): string
    {
        return Catalog::current()->message('auth.multi_factor.app.label');
    }

    public function isEnabled(Authenticatable $user): bool
    {
        return FactorColumns::has($user, FactorColumns::SECRET);
    }

    public function codeLength(): int
    {
        return self::CODE_LENGTH;
    }

    public function sendCode(MultiFactorChallenge $challenge): bool
    {
        return false;
    }

    public function actions(): array
    {
        return [];
    }

    /** Takes a code of the user's app, whose step the update spends: of two answers with one code, one passes. */
    public function verify(MultiFactorChallenge $challenge, #[SensitiveParameter] string $answer): bool
    {
        $secret = FactorColumns::text($challenge->user, FactorColumns::SECRET);
        $step = $secret === null ? null : $this->step($secret, $answer);
        if ($step === null) {
            return false;
        }
        $model = FactorColumns::model($challenge->user);

        return $model->newQueryWithoutScopes()->whereKey($model->getKey())->whereNotNull(FactorColumns::SECRET)
            ->where(fn (Builder $last) => $last->whereNull(FactorColumns::STEP)->orWhere(FactorColumns::STEP, '<', $step))
            ->toBase()->update([FactorColumns::STEP => $step]) === 1;
    }

    /** @return array{secret: string, url: string} A new key, which nothing keeps yet. */
    public function newSecret(Authenticatable $user): array
    {
        $secret = $this->codes->generateSecretKey(self::SECRET_LENGTH);
        $brand = $this->settings->brandName ?? $this->panel->brandName ?? config()->string('app.name');

        // A colon parts the two in the app's label.
        return ['secret' => $secret, 'url' => $this->codes->getQRCodeUrl(str_replace(':', ' ', $brand), SecondFactors::accountName($user), $secret)];
    }

    /** @return list<string>|null The recovery codes that the user keeps, or null when the code isn't the key's. */
    public function enable(Authenticatable $user, #[SensitiveParameter] string $secret, #[SensitiveParameter] string $code): ?array
    {
        $step = $this->step($secret, $code);
        $recovery = $this->newRecoveryCodes();
        $isEnabled = $step !== null && FactorColumns::change($user, function (Authenticatable $held) use ($secret, $step, $recovery): bool {
            if ($this->isEnabled($held)) {
                return false;
            }
            FactorColumns::model($held)->forceFill([FactorColumns::SECRET => $secret, FactorColumns::STEP => $step, ...$this->hashed($recovery)]);

            return true;
        });

        return $isEnabled ? $recovery : null;
    }

    public function disable(Authenticatable $user): void
    {
        FactorColumns::change($user, function (Authenticatable $held): bool {
            FactorColumns::model($held)->forceFill([
                FactorColumns::SECRET => null,
                FactorColumns::STEP => null,
                ...($this->settings->isRecoverable ? [FactorColumns::RECOVERY => null] : []),
            ]);

            return true;
        });
    }

    /** @return list<string> */
    public function regenerateRecoveryCodes(Authenticatable $user): array
    {
        $codes = $this->newRecoveryCodes();
        $isSaved = FactorColumns::change($user, function (Authenticatable $held) use ($codes): bool {
            FactorColumns::model($held)->forceFill($this->hashed($codes));

            return $this->isEnabled($held);
        });

        return $isSaved ? $codes : [];
    }

    public function recoveryCodesLeft(Authenticatable $user): int
    {
        return $this->settings->isRecoverable && $this->isEnabled($user) ? count(FactorColumns::list($user, FactorColumns::RECOVERY)) : 0;
    }

    /** Takes a recovery code, which then passes no more. */
    public function spendRecoveryCode(Authenticatable $user, #[SensitiveParameter] string $code): bool
    {
        if ($this->recoveryCodesLeft($user) === 0) {
            return false;
        }
        $hash = self::hash($code);

        return FactorColumns::change($user, function (Authenticatable $held) use ($hash): bool {
            $codes = $this->isEnabled($held) ? FactorColumns::list($held, FactorColumns::RECOVERY) : [];
            $left = array_values(array_filter($codes, fn (mixed $known): bool => ! is_string($known) || ! hash_equals($known, $hash)));
            FactorColumns::model($held)->forceFill([FactorColumns::RECOVERY => $left]);

            return count($left) < count($codes);
        });
    }

    /** A code has too many random bits to guess from its hash, so a slow one would only slow each login down. */
    public static function hash(#[SensitiveParameter] string $code): string
    {
        return hash('sha256', $code);
    }

    /** The code that the user's app shows, which a test types. */
    public function current(Authenticatable $user): string
    {
        return $this->codes->oathTotp((string) FactorColumns::text($user, FactorColumns::SECRET), self::now());
    }

    // An app's clock may be a step off either way.
    private function step(#[SensitiveParameter] string $secret, #[SensitiveParameter] string $code): ?int
    {
        return array_find([self::now(), self::now() - 1, self::now() + 1], fn (int $step): bool => hash_equals($this->codes->oathTotp($secret, $step), $code));
    }

    private static function now(): int
    {
        return intdiv((int) now()->getTimestamp(), self::STEP_SECONDS);
    }

    /** @return list<string> */
    private function newRecoveryCodes(): array
    {
        return $this->settings->isRecoverable
            ? array_map(fn (): string => Str::random(10).'-'.Str::random(10), range(1, $this->settings->recoveryCodeCount))
            : [];
    }

    /**
     * @param  list<string>  $codes
     * @return array<string, list<string>>
     */
    private function hashed(#[SensitiveParameter] array $codes): array
    {
        return $this->settings->isRecoverable ? [FactorColumns::RECOVERY => array_map(self::hash(...), $codes)] : [];
    }
}
