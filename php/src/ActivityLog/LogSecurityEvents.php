<?php

declare(strict_types=1);

namespace Halogen\ActivityLog;

use Halogen\Events\AccessTokenCreated;
use Halogen\Events\AccessTokenRevoked;
use Halogen\Events\AccountDeleted;
use Halogen\Events\AiClientAuthorized;
use Halogen\Events\AiClientRevoked;
use Halogen\Events\AiScopeElevated;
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
use Halogen\Events\OtherDevicesLoggedOut;
use Halogen\Events\PasswordChanged;
use Halogen\Events\RecoveryCodesRegenerated;
use Halogen\Events\SecondFactorChanged;
use Halogen\Events\SecondFactorFailed;
use Halogen\PanelDefinition;
use Halogen\PanelResources;
use Halogen\Panels;
use Illuminate\Auth\Events\Login;
use Illuminate\Auth\Events\Logout;
use Illuminate\Auth\Events\PasswordReset;
use Illuminate\Contracts\Auth\Authenticatable;
use Illuminate\Contracts\Foundation\Application;

/**
 * Logs what the panel's users do beside its records. The act is done by then, so a log that fails is reported and stops
 * nothing.
 *
 * @internal
 */
final readonly class LogSecurityEvents
{
    public const array EVENTS = [
        AccessTokenCreated::class, AccessTokenRevoked::class, AiClientAuthorized::class, AiClientRevoked::class, AiScopeElevated::class,
        AccountDeleted::class, AuthorizationDenied::class, EmailChanged::class, EmailChangeRequested::class, EmailChangeReverted::class,
        ExportDownloaded::class, ImpersonationStarted::class, ImpersonationStopped::class, ImportEnded::class, ImportStarted::class,
        LoggedOutForInactivity::class, LoginExpired::class, Login::class, Logout::class, OtherDevicesLoggedOut::class, PasswordChanged::class, PasswordReset::class, RecoveryCodesRegenerated::class, SecondFactorChanged::class, SecondFactorFailed::class,
    ];

    public function __construct(private Application $app, private Panels $panels, private ActivityRecorder $recorder) {}

    public function handle(AccessTokenCreated|AccessTokenRevoked|AccountDeleted|AiClientAuthorized|AiClientRevoked|AiScopeElevated|AuthorizationDenied|EmailChanged|EmailChangeRequested|EmailChangeReverted|ExportDownloaded|ImpersonationStarted|ImpersonationStopped|ImportEnded|ImportStarted|LoggedOutForInactivity|LoginExpired|Login|Logout|OtherDevicesLoggedOut|PasswordChanged|PasswordReset|RecoveryCodesRegenerated|SecondFactorChanged|SecondFactorFailed $event): void
    {
        rescue(fn () => $this->log($event));
    }

    private function log(AccessTokenCreated|AccessTokenRevoked|AccountDeleted|AiClientAuthorized|AiClientRevoked|AiScopeElevated|AuthorizationDenied|EmailChanged|EmailChangeRequested|EmailChangeReverted|ExportDownloaded|ImpersonationStarted|ImpersonationStopped|ImportEnded|ImportStarted|LoggedOutForInactivity|LoginExpired|Login|Logout|OtherDevicesLoggedOut|PasswordChanged|PasswordReset|RecoveryCodesRegenerated|SecondFactorChanged|SecondFactorFailed $event): void
    {
        if ($event instanceof Login || $event instanceof Logout || $event instanceof PasswordReset) {
            $this->account($event);

            return;
        }
        $panel = $this->panels->get($event->panel);
        if ($panel->activityLog === null || $event instanceof SecondFactorFailed && $event->isRepeated) {
            return;
        }
        match (true) {
            $event instanceof AccessTokenCreated => $this->recorder->security($panel, LoggedEvent::AccessTokenCreated, $event->actor, self::known(['token' => $event->name, 'scopes' => implode(' ', $event->abilities), 'ip' => $event->ip])),
            $event instanceof AccessTokenRevoked => $this->recorder->security($panel, LoggedEvent::AccessTokenRevoked, $event->actor, self::known(['token' => $event->name, 'account' => $event->user === $event->actor ? null : $event->user, 'ip' => $event->ip])),
            $event instanceof AiClientAuthorized => $this->recorder->security($panel, LoggedEvent::AiClientAuthorized, $event->actor, self::known([...self::client($event), 'scopes' => implode(' ', $event->abilities), 'issuer' => $event->issuer, 'ip' => $event->ip])),
            $event instanceof AiClientRevoked => $this->recorder->security($panel, LoggedEvent::AiClientRevoked, $event->actor, self::known([...self::client($event), 'account' => $event->user === $event->actor ? null : $event->user, 'ip' => $event->ip])),
            $event instanceof AiScopeElevated => $this->recorder->security($panel, LoggedEvent::AiScopeElevated, $event->actor, self::known([...self::client($event), 'scopes' => implode(' ', $event->added), 'ip' => $event->ip])),
            $event instanceof AccountDeleted => $this->recorder->security($panel, LoggedEvent::AccountDeleted, $event->actor, ['account' => (string) $event->actor, 'ip' => $event->ip]),
            $event instanceof AuthorizationDenied => $this->recorder->security($panel, LoggedEvent::AuthorizationDenied, $event->actor, ['method' => $event->method, 'path' => '/'.ltrim($event->path, '/')]),
            $event instanceof EmailChanged => $this->recorder->security($panel, LoggedEvent::EmailChanged, $event->actor, ['ip' => $event->ip]),
            $event instanceof EmailChangeRequested => $this->recorder->security($panel, LoggedEvent::EmailChangeRequested, $event->actor, ['ip' => $event->ip]),
            $event instanceof EmailChangeReverted => $this->recorder->security($panel, LoggedEvent::EmailChangeReverted, $event->actor, ['ip' => $event->ip]),
            $event instanceof ImpersonationStarted => $this->recorder->security($panel, LoggedEvent::ImpersonationStarted, $event->actor, ['account' => (string) $event->impersonated, 'ip' => $event->ip]),
            $event instanceof ImpersonationStopped => $this->recorder->security($panel, LoggedEvent::ImpersonationStopped, $event->actor, ['account' => (string) $event->impersonated, 'ip' => $event->ip]),
            $event instanceof LoggedOutForInactivity => $this->recorder->security($panel, LoggedEvent::LoggedOutForInactivity, $event->actor, ['ip' => $event->ip]),
            $event instanceof LoginExpired => $this->recorder->security($panel, LoggedEvent::LoginExpired, $event->actor, ['ip' => $event->ip]),
            $event instanceof OtherDevicesLoggedOut => $this->recorder->security($panel, LoggedEvent::OtherDevicesLoggedOut, $event->actor, ['ip' => $event->ip]),
            $event instanceof PasswordChanged => $this->recorder->security($panel, LoggedEvent::PasswordChanged, $event->actor, ['ip' => $event->ip]),
            $event instanceof RecoveryCodesRegenerated => $this->recorder->security($panel, LoggedEvent::RecoveryCodesRegenerated, $event->actor, ['ip' => $event->ip]),
            $event instanceof SecondFactorChanged => $this->factor($panel, $event),
            $event instanceof SecondFactorFailed => $this->recorder->security($panel, LoggedEvent::SecondFactorFailed, $event->actor, self::known(['factor' => $event->factor, 'ip' => $event->ip])),
            $event instanceof ExportDownloaded => $this->transfer($panel, LoggedEvent::ExportDownloaded, $event, ['file' => $event->file]),
            $event instanceof ImportStarted => $this->transfer($panel, LoggedEvent::ImportStarted, $event, ['rows' => $event->rows]),
            $event instanceof ImportEnded => $this->transfer($panel, match ($event->end) {
                ImportEnd::Finished => LoggedEvent::ImportFinished,
                ImportEnd::Failed => LoggedEvent::ImportFailed,
                ImportEnd::Cancelled => LoggedEvent::ImportCancelled,
            }, $event, ['written' => $event->written, 'refused' => $event->failed], $event->tenant),
        };
    }

    /**
     * An app names itself, so its ID stands beside the name.
     *
     * @return array{client: string, client_id: string}
     */
    private static function client(AiClientAuthorized|AiClientRevoked|AiScopeElevated $event): array
    {
        return ['client' => $event->name, 'client_id' => $event->client];
    }

    /**
     * @param  array<string, string|null>  $details
     * @return array<string, string>
     */
    private static function known(array $details): array
    {
        return array_filter($details, fn (?string $detail): bool => $detail !== null);
    }

    private function factor(PanelDefinition $panel, SecondFactorChanged $event): void
    {
        if ($event->factor === 'passkey') {
            $this->recorder->security($panel, $event->isEnabled ? LoggedEvent::PasskeyAdded : LoggedEvent::PasskeyRemoved, $event->actor, ['ip' => $event->ip]);

            return;
        }
        $this->recorder->security($panel, $event->isEnabled ? LoggedEvent::SecondFactorEnabled : LoggedEvent::SecondFactorDisabled, $event->actor, ['factor' => $event->factor, 'ip' => $event->ip]);
    }

    /** @param array<string, int|string> $details */
    private function transfer(PanelDefinition $panel, LoggedEvent $logged, ExportDownloaded|ImportStarted|ImportEnded $event, array $details, int|string|null $tenant = null): void
    {
        if ($event->resource === ActivityResource::class) {
            $this->recorder->security($panel, $logged, $event->actor, $details, ActivityResource::SLUG);

            return;
        }
        $resource = PanelResources::build($panel, $this->app)[$event->resource] ?? null;
        if ($resource?->hasActivityLog() === true) {
            $this->recorder->security($panel, $logged, $event->actor, $details, $resource->declaredPath(), $tenant === null ? null : (string) $tenant);
        }
    }

    /** Laravel's own events name no panel: they are of the one that serves the request, where its guard's user acts. */
    private function account(Login|Logout|PasswordReset $event): void
    {
        $panel = $this->app->bound(PanelDefinition::class) ? $this->app->make(PanelDefinition::class) : null;
        /** @var Authenticatable|null $user Null for a logout of nobody. */
        $user = $event->user;
        $id = $user?->getAuthIdentifier();
        if ($panel === null || ! $event instanceof PasswordReset && $event->guard !== $panel->guard || ! is_int($id) && ! is_string($id)) {
            return;
        }
        match (true) {
            $event instanceof Login => $this->recorder->security($panel, LoggedEvent::LoggedIn, $id, ['ip' => request()->ip()]),
            $event instanceof Logout => $this->recorder->security($panel, LoggedEvent::LoggedOut, $id),
            $event instanceof PasswordReset => $this->recorder->security($panel, LoggedEvent::PasswordReset, $id, ['ip' => request()->ip()]),
        };
    }
}
