<?php

declare(strict_types=1);

namespace Halogen\Security;

use Halogen\Events\AccountDeleted;
use Halogen\Events\AuthorizationDenied;
use Halogen\Events\ExportDownloaded;
use Halogen\Events\ImportEnded;
use Halogen\Events\ImportStarted;
use Halogen\Events\PasswordConfirmationFailed;
use Halogen\Events\PasswordConfirmed;
use Halogen\Events\PasswordUpdated;
use Halogen\PanelDefinition;
use Illuminate\Auth\Events\Failed;
use Illuminate\Auth\Events\Lockout;
use Illuminate\Auth\Events\Login;
use Illuminate\Auth\Events\Logout;
use Illuminate\Auth\Events\PasswordReset;
use Illuminate\Auth\Events\PasswordResetLinkSent;
use Illuminate\Contracts\Auth\Authenticatable;
use Illuminate\Contracts\Foundation\Application;
use Illuminate\Http\Request;
use Psr\Log\LoggerInterface;

/**
 * Writes to the application's log who came and went, who was refused, and who took records out or brought them in.
 * Laravel's own events are logged of a panel's requests alone.
 *
 * @internal
 */
final readonly class SecurityLog
{
    /** @var list<class-string> */
    public const array EVENTS = [
        Failed::class, Lockout::class, Login::class, Logout::class, PasswordReset::class, PasswordResetLinkSent::class,
        AccountDeleted::class, AuthorizationDenied::class, ExportDownloaded::class, ImportEnded::class, ImportStarted::class,
        PasswordConfirmationFailed::class, PasswordConfirmed::class, PasswordUpdated::class,
    ];

    public function __construct(private Application $app, private LoggerInterface $log) {}

    public function handle(object $event): void
    {
        match (true) {
            $event instanceof AuthorizationDenied => $this->log->warning('Panel authorization denied', get_object_vars($event)),
            $event instanceof PasswordConfirmationFailed => $this->log->warning('Panel password confirmation failed', get_object_vars($event)),
            $event instanceof PasswordConfirmed => $this->log->info('Panel password confirmed', get_object_vars($event)),
            $event instanceof ImportEnded && $event->isStopped => $this->log->warning('Panel import stopped', get_object_vars($event)),
            $event instanceof ImportEnded => $this->log->info('Panel import ended', get_object_vars($event)),
            $event instanceof ImportStarted => $this->log->info('Panel import started', get_object_vars($event)),
            $event instanceof ExportDownloaded => $this->log->info('Panel export downloaded', get_object_vars($event)),
            $event instanceof PasswordUpdated => $this->log->info('Panel password changed', get_object_vars($event)),
            $event instanceof AccountDeleted => $this->log->info('Panel account deleted', get_object_vars($event)),
            $this->app->bound(PanelDefinition::class) => $this->account($event, $this->app->make(PanelDefinition::class)->id, $this->app->make(Request::class)),
            default => null,
        };
    }

    private function account(object $event, string $panel, Request $request): void
    {
        $ip = $request->ip();
        match (true) {
            $event instanceof Failed => $this->log->warning('Panel login failed', ['panel' => $panel, 'login' => $event->credentials['email'] ?? null, 'ip' => $ip]),
            $event instanceof Lockout => $this->log->warning('Panel login locked out', ['panel' => $panel, 'login' => $request->input('email'), 'ip' => $ip]),
            $event instanceof Login => $this->log->info('Panel login', ['panel' => $panel, 'actor' => self::key($event->user), 'ip' => $ip]),
            $event instanceof Logout => $this->log->info('Panel logout', ['panel' => $panel, 'actor' => self::key($event->user)]),
            $event instanceof PasswordResetLinkSent => $this->log->info('Panel password reset requested', ['panel' => $panel, 'email' => $request->input('email'), 'ip' => $ip]),
            $event instanceof PasswordReset => $this->log->info('Panel password reset', ['panel' => $panel, 'actor' => self::key($event->user), 'ip' => $ip]),
            default => null,
        };
    }

    // Laravel's events don't tell what kind of user they hold.
    private static function key(mixed $user): mixed
    {
        return $user instanceof Authenticatable ? $user->getAuthIdentifier() : null;
    }
}
