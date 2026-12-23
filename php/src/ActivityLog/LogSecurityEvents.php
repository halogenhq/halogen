<?php

declare(strict_types=1);

namespace Halogen\ActivityLog;

use Halogen\Events\AccountDeleted;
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
use Halogen\Events\PasswordChanged;
use Halogen\Events\RecoveryCodesRegenerated;
use Halogen\Events\SecondFactorChanged;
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
        AccountDeleted::class, AuthorizationDenied::class, EmailChanged::class, EmailChangeRequested::class, EmailChangeReverted::class,
        ExportDownloaded::class, ImpersonationStarted::class, ImpersonationStopped::class, ImportEnded::class, ImportStarted::class,
        Login::class, Logout::class, PasswordChanged::class, PasswordReset::class, RecoveryCodesRegenerated::class, SecondFactorChanged::class,
    ];

    public function __construct(private Application $app, private Panels $panels, private ActivityRecorder $recorder) {}

    public function handle(AccountDeleted|AuthorizationDenied|EmailChanged|EmailChangeRequested|EmailChangeReverted|ExportDownloaded|ImpersonationStarted|ImpersonationStopped|ImportEnded|ImportStarted|Login|Logout|PasswordChanged|PasswordReset|RecoveryCodesRegenerated|SecondFactorChanged $event): void
    {
        rescue(fn () => $this->log($event));
    }

    private function log(AccountDeleted|AuthorizationDenied|EmailChanged|EmailChangeRequested|EmailChangeReverted|ExportDownloaded|ImpersonationStarted|ImpersonationStopped|ImportEnded|ImportStarted|Login|Logout|PasswordChanged|PasswordReset|RecoveryCodesRegenerated|SecondFactorChanged $event): void
    {
        if ($event instanceof Login || $event instanceof Logout || $event instanceof PasswordReset) {
            $this->account($event);

            return;
        }
        $panel = $this->panels->get($event->panel);
        if ($panel->activityLog === null) {
            return;
        }
        match (true) {
            $event instanceof AccountDeleted => $this->recorder->security($panel, LoggedEvent::AccountDeleted, $event->actor, ['account' => (string) $event->actor, 'ip' => $event->ip]),
            $event instanceof AuthorizationDenied => $this->recorder->security($panel, LoggedEvent::AuthorizationDenied, $event->actor, ['method' => $event->method, 'path' => '/'.ltrim($event->path, '/')]),
            $event instanceof EmailChanged => $this->recorder->security($panel, LoggedEvent::EmailChanged, $event->actor, ['ip' => $event->ip]),
            $event instanceof EmailChangeRequested => $this->recorder->security($panel, LoggedEvent::EmailChangeRequested, $event->actor, ['ip' => $event->ip]),
            $event instanceof EmailChangeReverted => $this->recorder->security($panel, LoggedEvent::EmailChangeReverted, $event->actor, ['ip' => $event->ip]),
            $event instanceof ImpersonationStarted => $this->recorder->security($panel, LoggedEvent::ImpersonationStarted, $event->actor, ['account' => (string) $event->impersonated, 'ip' => $event->ip]),
            $event instanceof ImpersonationStopped => $this->recorder->security($panel, LoggedEvent::ImpersonationStopped, $event->actor, ['account' => (string) $event->impersonated, 'ip' => $event->ip]),
            $event instanceof PasswordChanged => $this->recorder->security($panel, LoggedEvent::PasswordChanged, $event->actor, ['ip' => $event->ip]),
            $event instanceof RecoveryCodesRegenerated => $this->recorder->security($panel, LoggedEvent::RecoveryCodesRegenerated, $event->actor, ['ip' => $event->ip]),
            $event instanceof SecondFactorChanged => $this->factor($panel, $event),
            $event instanceof ExportDownloaded => $this->transfer($panel, LoggedEvent::ExportDownloaded, $event, ['file' => $event->file]),
            $event instanceof ImportStarted => $this->transfer($panel, LoggedEvent::ImportStarted, $event, ['rows' => $event->rows]),
            $event instanceof ImportEnded => $this->transfer($panel, match ($event->end) {
                ImportEnd::Finished => LoggedEvent::ImportFinished,
                ImportEnd::Failed => LoggedEvent::ImportFailed,
                ImportEnd::Cancelled => LoggedEvent::ImportCancelled,
            }, $event, ['written' => $event->written, 'refused' => $event->failed], $event->tenant),
        };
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
