<?php

declare(strict_types=1);

namespace Halogen\Security;

use Halogen\Events\AccessTokenCreated;
use Halogen\Events\AccessTokenRevoked;
use Halogen\Events\AccountDeleted;
use Halogen\Events\AiClientAuthorized;
use Halogen\Events\AiClientRevoked;
use Halogen\Events\AiGrantRefused;
use Halogen\Events\AiScopeElevated;
use Halogen\Events\AiToolCalled;
use Halogen\Events\AuthorizationDenied;
use Halogen\Events\EmailChanged;
use Halogen\Events\EmailChangeRequested;
use Halogen\Events\EmailChangeReverted;
use Halogen\Events\ExportDownloaded;
use Halogen\Events\ImpersonationStarted;
use Halogen\Events\ImpersonationStopped;
use Halogen\Events\ImportEnd;
use Halogen\Events\ImportEnded;
use Halogen\Events\ImportStarted;
use Halogen\Events\LoggedOutForInactivity;
use Halogen\Events\LoginExpired;
use Halogen\Events\Origin;
use Halogen\Events\OtherDevicesLoggedOut;
use Halogen\Events\PasswordChanged;
use Halogen\Events\PasswordConfirmationFailed;
use Halogen\Events\PasswordConfirmed;
use Halogen\Events\RecoveryCodesRegenerated;
use Halogen\Events\SecondFactorChanged;
use Halogen\Events\SecondFactorFailed;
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
use Illuminate\Support\Arr;
use Psr\Log\LoggerInterface;
use Psr\Log\LogLevel;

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
        AccessTokenCreated::class, AccessTokenRevoked::class, AiClientAuthorized::class, AiClientRevoked::class, AiGrantRefused::class, AiScopeElevated::class, AiToolCalled::class,
        AccountDeleted::class, AuthorizationDenied::class, EmailChanged::class, EmailChangeRequested::class, EmailChangeReverted::class,
        ExportDownloaded::class, ImpersonationStarted::class, ImpersonationStopped::class, ImportEnded::class, ImportStarted::class,
        LoggedOutForInactivity::class, LoginExpired::class, OtherDevicesLoggedOut::class, PasswordChanged::class, PasswordConfirmationFailed::class, PasswordConfirmed::class, RecoveryCodesRegenerated::class, SecondFactorChanged::class, SecondFactorFailed::class,
    ];

    public function __construct(private Application $app, private LoggerInterface $log) {}

    public function handle(object $event): void
    {
        match (true) {
            $event instanceof AuthorizationDenied => $this->log->warning('Panel authorization denied', [...get_object_vars($event), ...self::origin()]),
            $event instanceof PasswordConfirmationFailed => $this->log->warning('Panel password confirmation failed', get_object_vars($event)),
            $event instanceof PasswordConfirmed => $this->log->info('Panel password confirmed', get_object_vars($event)),
            $event instanceof ImportEnded => $this->log->log($event->end === ImportEnd::Finished ? LogLevel::INFO : LogLevel::WARNING, 'Panel import '.strtolower($event->end->name), Arr::except(get_object_vars($event), 'end')),
            $event instanceof SecondFactorFailed => $this->log->warning('Panel second factor failed', Arr::except(get_object_vars($event), 'isRepeated')),
            $event instanceof SecondFactorChanged => $this->log->log($event->isEnabled ? LogLevel::INFO : LogLevel::WARNING, 'Panel second factor '.($event->isEnabled ? 'enabled' : 'disabled'), get_object_vars($event)),
            $event instanceof ImportStarted => $this->log->info('Panel import started', get_object_vars($event)),
            $event instanceof ExportDownloaded => $this->log->info('Panel export downloaded', get_object_vars($event)),
            $event instanceof LoggedOutForInactivity => $this->log->info('Panel logout for inactivity', get_object_vars($event)),
            $event instanceof LoginExpired => $this->log->info('Panel login expired', get_object_vars($event)),
            $event instanceof OtherDevicesLoggedOut => $this->log->info('Panel other devices logged out', get_object_vars($event)),
            $event instanceof PasswordChanged => $this->log->info('Panel password changed', get_object_vars($event)),
            $event instanceof RecoveryCodesRegenerated => $this->log->info('Panel recovery codes regenerated', get_object_vars($event)),
            $event instanceof EmailChangeRequested => $this->log->info('Panel email change requested', get_object_vars($event)),
            $event instanceof EmailChanged => $this->log->info('Panel email changed', get_object_vars($event)),
            $event instanceof EmailChangeReverted => $this->log->warning('Panel email change reverted', get_object_vars($event)),
            $event instanceof ImpersonationStarted => $this->log->warning('Panel impersonation started', get_object_vars($event)),
            $event instanceof ImpersonationStopped => $this->log->info('Panel impersonation stopped', get_object_vars($event)),
            $event instanceof AccessTokenCreated => $this->log->info('Panel access token created', get_object_vars($event)),
            $event instanceof AccessTokenRevoked => $this->log->info('Panel access token revoked', get_object_vars($event)),
            $event instanceof AiClientAuthorized => $this->log->info('Panel AI client authorized', get_object_vars($event)),
            $event instanceof AiClientRevoked => $this->log->info('Panel AI client revoked', get_object_vars($event)),
            $event instanceof AiScopeElevated => $this->log->info('Panel AI scope elevated', get_object_vars($event)),
            $event instanceof AiGrantRefused => $this->log->warning('Panel AI grant refused', get_object_vars($event)),
            $event instanceof AiToolCalled => $this->log->info('Panel AI tool called', [...get_object_vars($event), 'origin' => $event->origin?->toArray(), 'outcome' => $event->outcome->value]),
            $event instanceof AccountDeleted => $this->log->info('Panel account deleted', get_object_vars($event)),
            $this->app->bound(PanelDefinition::class) => $this->account($event, $this->app->make(PanelDefinition::class), $this->app->make(Request::class)),
            default => null,
        };
    }

    private function account(object $event, PanelDefinition $definition, Request $request): void
    {
        $panel = $definition->id;
        $login = $definition->accounts->loginField;
        $ip = $request->ip();
        match (true) {
            $event instanceof Failed => $this->log->warning('Panel login failed', ['panel' => $panel, 'login' => $event->credentials[$login] ?? null, 'ip' => $ip]),
            $event instanceof Lockout => $this->log->warning('Panel login locked out', ['panel' => $panel, 'login' => $request->input($login), 'ip' => $ip]),
            $event instanceof Login => $this->log->info('Panel login', ['panel' => $panel, 'actor' => self::key($event->user), 'ip' => $ip]),
            $event instanceof Logout => $this->log->info('Panel logout', ['panel' => $panel, 'actor' => self::key($event->user)]),
            $event instanceof PasswordResetLinkSent => $this->log->info('Panel password reset requested', ['panel' => $panel, 'email' => $request->input('email'), 'ip' => $ip]),
            $event instanceof PasswordReset => $this->log->info('Panel password reset', ['panel' => $panel, 'actor' => self::key($event->user), 'ip' => $ip]),
            default => null,
        };
    }

    /** @return array<string, string> The client's name, never its token. */
    private static function origin(): array
    {
        $origin = Origin::current();

        return array_filter(['origin' => $origin->kind->value ?? 'panel', 'client' => $origin?->client, 'impersonator' => $origin?->impersonator], is_string(...));
    }

    // Laravel's events don't tell what kind of user they hold.
    private static function key(mixed $user): mixed
    {
        return $user instanceof Authenticatable ? $user->getAuthIdentifier() : null;
    }
}
