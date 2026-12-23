<?php

declare(strict_types=1);

namespace Halogen\Accounts;

use Closure;
use Illuminate\Bus\Queueable;
use Illuminate\Contracts\Queue\ShouldBeEncrypted;
use Illuminate\Contracts\Queue\ShouldQueue;
use Illuminate\Notifications\Messages\MailMessage;
use Illuminate\Notifications\Notification;
use SensitiveParameter;

/** The mail with the code that an {@see EmailAuthentication} asks for. */
final class EmailAuthenticationCode extends Notification implements ShouldBeEncrypted, ShouldQueue
{
    use Queueable;

    /** @var (Closure(mixed, string, int): MailMessage)|null */
    private static ?Closure $toMailCallback = null;

    /**
     * @internal
     *
     * @param  list<string>  $lines  Those of the mail around its code, in the user's language.
     */
    public function __construct(#[SensitiveParameter] public readonly string $code, public readonly int $expiresInMinutes, private readonly string $subject, private readonly array $lines) {}

    /**
     * Writes the application's own mail.
     *
     * @param  (Closure(mixed $user, string $code, int $expiresInMinutes): MailMessage)|null  $callback
     */
    public static function toMailUsing(?Closure $callback): void
    {
        self::$toMailCallback = $callback;
    }

    /** @return list<string> */
    public function via(): array
    {
        return ['mail'];
    }

    public function toMail(mixed $notifiable): MailMessage
    {
        if (self::$toMailCallback !== null) {
            return (self::$toMailCallback)($notifiable, $this->code, $this->expiresInMinutes);
        }
        [$intro, $expiry, $unexpected] = $this->lines;

        return (new MailMessage)->subject($this->subject)->line($intro)->line("**{$this->code}**")->line($expiry)->line($unexpected);
    }
}
