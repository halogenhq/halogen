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

/** The mail with the link that makes the new address the user's, which goes to that address. */
final class EmailChangeLink extends Notification implements ShouldBeEncrypted, ShouldQueue
{
    use Queueable;

    /** @var (Closure(string, string): MailMessage)|null */
    private static ?Closure $toMailCallback = null;

    /**
     * @internal
     *
     * @param  string  $email  The new address.
     * @param  list<string>  $intro
     */
    public function __construct(
        #[SensitiveParameter] public readonly string $url,
        public readonly string $email,
        private readonly string $subject,
        private readonly array $intro,
        private readonly string $action,
        private readonly string $expiry,
        private readonly string $unexpected,
    ) {}

    /**
     * Writes the application's own mail.
     *
     * @param  (Closure(string $url, string $email): MailMessage)|null  $callback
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

    public function toMail(): MailMessage
    {
        if (self::$toMailCallback !== null) {
            return (self::$toMailCallback)($this->url, $this->email);
        }

        return (new MailMessage)->subject($this->subject)->lines($this->intro)->action($this->action, $this->url)->line($this->expiry)->line($this->unexpected);
    }
}
