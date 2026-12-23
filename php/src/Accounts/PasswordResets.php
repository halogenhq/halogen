<?php

declare(strict_types=1);

namespace Halogen\Accounts;

use Halogen\Ai\ActingPrograms;
use Halogen\Http\PanelAccess;
use Halogen\PanelDefinition;
use Illuminate\Auth\Events\PasswordReset;
use Illuminate\Auth\Events\PasswordResetLinkSent;
use Illuminate\Auth\Passwords\PasswordBroker;
use Illuminate\Contracts\Auth\Authenticatable;
use Illuminate\Contracts\Auth\CanResetPassword;
use Illuminate\Contracts\Auth\PasswordBrokerFactory;
use Illuminate\Contracts\Foundation\Application;
use Illuminate\Contracts\Hashing\Hasher;
use Illuminate\Contracts\Notifications\Dispatcher;
use Illuminate\Database\Eloquent\Model;
use Illuminate\Support\Str;
use Illuminate\Support\Timebox;
use LogicException;
use SensitiveParameter;
use Throwable;

/** @internal */
final readonly class PasswordResets
{
    public function __construct(
        private PanelDefinition $panel,
        private PanelAccess $access,
        private PasswordBrokerFactory $brokers,
        private Dispatcher $notifications,
        private Hasher $hasher,
        private Timebox $timebox,
        private Application $app,
        private ActingPrograms $programs,
    ) {}

    /** Emails a link to the account's address. Whether it did is nobody's to know. */
    public function request(string $email): void
    {
        $this->timebox->call(function () use ($email): void {
            try {
                if ($this->user($email) !== null) {
                    $this->broker()->sendResetLink(['email' => $email], function (CanResetPassword $user, #[SensitiveParameter] string $token): void {
                        $link = route("halogen.{$this->panel->id}.reset-password", ['token' => $token, 'email' => $user->getEmailForPasswordReset()]);
                        $this->notifications->send($user, (new ResetPasswordLink($token, $link))->locale($this->app->getLocale()));
                        event(new PasswordResetLinkSent($user));
                    });
                }
            } catch (Throwable $failure) {
                report($failure);
            }
        }, $this->panel->accounts->timeboxMilliseconds * 1000);
    }

    public function works(string $email, #[SensitiveParameter] string $token): bool
    {
        return $this->timebox->call(function () use ($email, $token): bool {
            $user = $this->user($email);

            return $user !== null && $this->broker()->tokenExists($user, $token);
        }, $this->panel->accounts->timeboxMilliseconds * 1000);
    }

    /** @return bool|null Whether the user's access tokens and connected clients ended with it, or null for a link that doesn't work. It works once. */
    public function reset(string $email, #[SensitiveParameter] string $token, #[SensitiveParameter] string $password): ?bool
    {
        return $this->timebox->call(function (Timebox $timebox) use ($email, $token, $password): ?bool {
            $ended = false;
            $status = $this->user($email) === null ? null
                : $this->broker()->reset(['email' => $email, 'token' => $token, 'password' => $password], function (CanResetPassword $user, #[SensitiveParameter] string $password) use (&$ended): void {
                    $ended = $this->store($user, $password);
                });
            if ($status !== PasswordBroker::PASSWORD_RESET) {
                return null;
            }
            $timebox->returnEarly();

            return $ended;
        }, $this->panel->accounts->timeboxMilliseconds * 1000);
    }

    // Whoever took over the account may have made a token or connected a client, which outlive its sessions.
    private function store(CanResetPassword $user, #[SensitiveParameter] string $password): bool
    {
        assert($user instanceof Authenticatable);
        self::write($user, $this->hasher->make($password));
        assert($user instanceof Model);
        // In no transaction, since a token issued before its commit would still find the client's consent.
        $ended = $this->programs->end($user);
        event(new PasswordReset($user));

        return $ended;
    }

    /** A new remember token, since a cookie of the old one logs in wherever no middleware compares the password. */
    public static function write(object $user, string $hash): void
    {
        if (! $user instanceof Model || ! $user instanceof Authenticatable) {
            throw new LogicException('The panel changes the password of an Eloquent model alone, and '.$user::class.' is none.');
        }
        $user->setRememberToken(Str::random(60));
        $user->forceFill([$user->getAuthPasswordName() => $hash])->saveOrFail();
    }

    /** The account of the address, where the panel lets its user in. */
    private function user(string $email): ?CanResetPassword
    {
        $user = $this->broker()->getUser(['email' => $email]);

        return $user instanceof Authenticatable && $this->access->admits($user) ? $user : null;
    }

    private function broker(): PasswordBroker
    {
        $broker = $this->brokers->broker(self::brokerOf($this->panel));

        return $broker instanceof PasswordBroker ? $broker : throw new LogicException("The [{$this->panel->id}] panel resets passwords through Laravel's own broker.");
    }

    /** The broker of the users whom the panel's guard logs in. */
    public static function brokerOf(PanelDefinition $panel): string
    {
        $provider = config("auth.guards.{$panel->guard}.provider");
        $brokers = array_filter(config()->array('auth.passwords'), fn (mixed $broker): bool => is_array($broker) && ($broker['provider'] ?? null) === $provider);
        $default = config('auth.defaults.passwords');

        return match (true) {
            $brokers === [] => throw new LogicException("No broker of `auth.passwords` resets the passwords of the [{$panel->guard}] guard's users."),
            is_string($default) && isset($brokers[$default]) => $default,
            default => (string) array_key_first($brokers),
        };
    }
}
