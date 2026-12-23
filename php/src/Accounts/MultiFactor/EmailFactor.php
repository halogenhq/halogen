<?php

declare(strict_types=1);

namespace Halogen\Accounts\MultiFactor;

use Halogen\Accounts\AccountThrottle;
use Halogen\Accounts\EmailAuthentication;
use Halogen\Accounts\EmailAuthenticationCode;
use Halogen\Accounts\MultiFactorChallenge;
use Halogen\Http\Catalog;
use Halogen\I18n\Catalogs;
use Halogen\PanelDefinition;
use Illuminate\Contracts\Auth\Authenticatable;
use Illuminate\Contracts\Notifications\Dispatcher;
use Illuminate\Contracts\Translation\HasLocalePreference;
use Illuminate\Support\Facades\Cache;
use SensitiveParameter;
use Symfony\Component\HttpKernel\Exception\TooManyRequestsHttpException;

/** @internal */
final readonly class EmailFactor implements BuiltinFactor
{
    private const int CODE_LENGTH = 6;

    private const int PER_MINUTE = 2;

    private const int LOCK_SECONDS = 10;

    private EmailAuthentication $settings;

    public function __construct(private PanelDefinition $panel, private AccountThrottle $throttle, private Dispatcher $notifications, private Catalogs $catalogs)
    {
        $this->settings = $panel->accounts->multiFactor->email ?? EmailAuthentication::make();
    }

    public function id(): string
    {
        return 'email';
    }

    public function label(): string
    {
        return Catalog::current()->message('auth.multi_factor.email.label');
    }

    public function isEnabled(Authenticatable $user): bool
    {
        return FactorColumns::has($user, FactorColumns::EMAIL);
    }

    public function codeLength(): int
    {
        return self::CODE_LENGTH;
    }

    public function actions(): array
    {
        return [];
    }

    /** Emails a code, which takes the place of the one before it in this browser alone. */
    public function sendCode(MultiFactorChallenge $challenge): bool
    {
        $id = $challenge->user->getAuthIdentifier();
        $wait = $this->throttle->hit('email-authentication', is_scalar($id) ? (string) $id : '', self::PER_MINUTE);
        if ($wait !== null) {
            throw new TooManyRequestsHttpException($wait);
        }
        $code = str_pad((string) random_int(0, 10 ** self::CODE_LENGTH - 1), self::CODE_LENGTH, '0', STR_PAD_LEFT);
        $key = $challenge->key('email-code');
        Cache::lock("{$key}:lock", self::LOCK_SECONDS)->block(self::LOCK_SECONDS, fn (): bool => Cache::put($key, self::hash($code), $this->settings->codeExpiry));

        $locale = ($challenge->user instanceof HasLocalePreference ? $challenge->user->preferredLocale() : null) ?? app()->getLocale();
        $catalog = $this->catalogs->of($this->panel, $locale);
        $minutes = (int) ceil($this->settings->codeExpiry / 60);
        $this->notifications->send($challenge->user, (new EmailAuthenticationCode($code, $minutes, $catalog->message('mail.sign_in_code.subject'), [
            $catalog->message('mail.sign_in_code.intro', ['app' => $this->panel->brandName ?? config()->string('app.name')]),
            $catalog->choice('mail.sign_in_code.expiry', $minutes),
            $catalog->message('mail.sign_in_code.unexpected'),
        ]))->locale($locale));

        return true;
    }

    public function verify(MultiFactorChallenge $challenge, #[SensitiveParameter] string $answer): bool
    {
        $key = $challenge->key('email-code');

        return (bool) Cache::lock("{$key}:lock", self::LOCK_SECONDS)->block(self::LOCK_SECONDS, function () use ($key, $answer): bool {
            $held = Cache::get($key);

            return is_string($held) && hash_equals($held, self::hash($answer)) && Cache::forget($key);
        });
    }

    public function save(Authenticatable $user, bool $isEnabled): void
    {
        FactorColumns::change($user, function (Authenticatable $held) use ($isEnabled): bool {
            FactorColumns::model($held)->forceFill([FactorColumns::EMAIL => $isEnabled]);

            return true;
        });
    }

    // Six digits are few enough to try each one against a plain hash.
    private static function hash(#[SensitiveParameter] string $code): string
    {
        return hash_hmac('sha256', $code, config()->string('app.key'));
    }
}
