<?php

declare(strict_types=1);

namespace Halogen\Accounts;

use Closure;
use DateTimeInterface;
use Halogen\Events\EmailChangeRequested;
use Halogen\Http\Catalog;
use Halogen\Http\CurrentPassword;
use Halogen\Http\PanelGuard;
use Halogen\I18n\Catalogs;
use Halogen\Notification;
use Halogen\PanelDefinition;
use Halogen\Schema\Status;
use Halogen\Support\Dispatch;
use Halogen\Support\RecordKey;
use Illuminate\Contracts\Auth\Authenticatable;
use Illuminate\Contracts\Auth\MustVerifyEmail;
use Illuminate\Contracts\Routing\UrlGenerator;
use Illuminate\Contracts\Translation\HasLocalePreference;
use Illuminate\Database\Eloquent\Model;
use Illuminate\Database\UniqueConstraintViolationException;
use Illuminate\Http\Request;
use Illuminate\Support\Facades\Cache;
use Illuminate\Support\Facades\DB;
use Illuminate\Support\Facades\Notification as Notifications;
use Illuminate\Support\Str;
use LogicException;
use Symfony\Component\HttpKernel\Exception\TooManyRequestsHttpException;

/**
 * A change of a user's email address, which waits for the link mailed to the new one. Nothing is stored meanwhile: a link names
 * both addresses, and works while the user's is still the one that it replaces.
 */
final readonly class EmailChange
{
    private const int REQUESTS_PER_MINUTE = 2;

    private const int VERIFICATION_MINUTES = 60;

    private const int REVERT_HOURS = 24;

    private const int LOCK_SECONDS = 10;

    /** @internal */
    public function __construct(
        private PanelDefinition $panel,
        private PanelGuard $guard,
        private PasswordConfirmation $confirmation,
        private AccountThrottle $throttle,
        private Catalogs $catalogs,
        private UrlGenerator $url,
        private Request $request,
    ) {}

    /**
     * Asks to change the logged in user's address, instead of writing it. A panel with `emailChangeVerification()` mails both
     * addresses, once the open transaction commits. The user showed that it's them just before: with the form's
     * `currentPassword()`, or on the page that asks for their password, where this sends them otherwise.
     *
     * @throws PasswordConfirmationRequired
     * @throws TooManyRequestsHttpException After two requests in a minute.
     */
    public static function request(Authenticatable&MustVerifyEmail $user, string $email): void
    {
        app(self::class)->ask($user, $email);
    }

    private function ask(Authenticatable&MustVerifyEmail $user, string $email): void
    {
        if (! $this->panel->accounts->verifiesEmailChanges) {
            throw new LogicException("EmailChange::request() needs `emailChangeVerification()` on the [{$this->panel->id}] panel.");
        }
        if (self::key($user) !== self::key($this->guard->guard()->user())) {
            throw new LogicException('EmailChange::request() changes the address of the user who is logged in, who alone can show that it\'s them.');
        }
        $old = $user->getEmailForVerification();
        if ($email === $old) {
            return;
        }
        if (! CurrentPassword::isGiven($this->request, $user)) {
            $this->confirmation->check($this->request);
        }
        $wait = $this->throttle->hit('email-change-request', self::key($user), self::REQUESTS_PER_MINUTE);
        if ($wait !== null) {
            throw new TooManyRequestsHttpException($wait);
        }
        DB::afterCommit(function () use ($user, $old, $email): void {
            $locale = ($user instanceof HasLocalePreference ? $user->preferredLocale() : null) ?? app()->getLocale();
            $catalog = $this->catalogs->of($this->panel, $locale);
            // The address might read as a link in the mail's Markdown.
            $words = ['app' => $this->panel->brandName ?? config()->string('app.name'), 'email' => (string) preg_replace('/[\[\]<>*`\\\\]/', '\\\\$0', $email)];
            // To the address as it is, which a user has changed by the time that a slow queue would ask them.
            Notifications::route('mail', $old)->notify((new EmailChangeNotice(
                $this->link('revert', now()->addHours(self::REVERT_HOURS), $user, $old, $email),
                $email,
                $catalog->message('mail.email_change_notice.subject'),
                [$catalog->message('mail.email_change_notice.intro', $words), $catalog->message('mail.email_change_notice.unexpected')],
                $catalog->message('mail.email_change_notice.action'),
                $catalog->choice('mail.email_change_notice.expiry', self::REVERT_HOURS),
            ))->locale($locale));
            Notifications::route('mail', $email)->notify((new EmailChangeLink(
                $this->link('verify', now()->addMinutes(self::VERIFICATION_MINUTES), $user, $email, $old),
                $email,
                $catalog->message('mail.email_change.subject'),
                [$catalog->message('mail.email_change.intro', $words)],
                $catalog->message('mail.email_change.action'),
                $catalog->choice('mail.email_change.expiry', self::VERIFICATION_MINUTES),
                $catalog->message('mail.email_change.unexpected'),
            ))->locale($locale));
            Dispatch::event(new EmailChangeRequested($this->panel->id, RecordKey::of($user->getAuthIdentifier()), $this->request->ip()));
            Notification::make(Catalog::current()->message('auth.email_change.sent', ['email' => $email]))->status(Status::Info)->send();
        });
    }

    /**
     * Makes the link's address the user's.
     *
     * @internal
     *
     * @return ?Authenticatable Null for a link that is used, or that the old address's link refused.
     */
    public function verify(string $key, string $email, string $from): ?Authenticatable
    {
        return $this->inTurn($key, function (Model&Authenticatable&MustVerifyEmail $user) use ($key, $email, $from): bool {
            return $user->getEmailForVerification() === $from && ! Cache::has($this->blocked($key, $email)) && $this->write($user, $email);
        });
    }

    /**
     * Keeps the old address, or puts it back, and refuses the new one's link from then on.
     *
     * @internal
     */
    public function revert(string $key, string $old, string $new): ?Authenticatable
    {
        return $this->inTurn($key, function (Model&Authenticatable&MustVerifyEmail $user) use ($key, $old, $new): bool {
            $current = $user->getEmailForVerification();
            if ($current !== $old && $current !== $new) {
                return false;
            }
            Cache::put($this->blocked($key, $new), true, now()->addMinutes(self::VERIFICATION_MINUTES));

            return $current === $old || $this->write($user, $old);
        });
    }

    /**
     * Both links of a change run under one lock, so that neither reads the address while the other writes it.
     *
     * @param  Closure(Model&Authenticatable&MustVerifyEmail): bool  $change
     */
    private function inTurn(string $key, Closure $change): ?Authenticatable
    {
        $changed = Cache::lock($this->cacheKey('lock', $key), self::LOCK_SECONDS)->block(self::LOCK_SECONDS, function () use ($key, $change): ?Authenticatable {
            $user = $this->guard->guard()->getProvider()->retrieveById($key);

            return $user instanceof Model && $user instanceof MustVerifyEmail && $change($user) ? $user : null;
        });

        return $changed instanceof Authenticatable ? $changed : null;
    }

    /** Whether no other account has the address, which the answer doesn't tell. */
    private function write(Model&MustVerifyEmail $user, string $email): bool
    {
        if ($user->newQueryWithoutScopes()->where('email', $email)->whereKeyNot($user->getKey())->exists()) {
            return false;
        }
        try {
            return $user->forceFill(['email' => $email])->markEmailAsVerified();
        } catch (UniqueConstraintViolationException) {
            return false;
        }
    }

    private function link(string $route, DateTimeInterface $until, Authenticatable $user, string $email, string $from): string
    {
        // A proxy may change the host that a full URL's signature would cover.
        return url($this->url->temporarySignedRoute("halogen.{$this->panel->id}.email-change.{$route}", $until, ['user' => self::key($user), 'email' => $email, 'from' => $from], absolute: false));
    }

    private function blocked(string $key, string $email): string
    {
        return $this->cacheKey('blocked', $key.'|'.Str::lower($email));
    }

    private function cacheKey(string $kind, string $of): string
    {
        return "halogen-email-change-{$kind}:{$this->panel->id}:".hash('sha256', $of);
    }

    private static function key(?Authenticatable $user): string
    {
        $id = $user?->getAuthIdentifier();

        return is_scalar($id) ? (string) $id : '';
    }
}
