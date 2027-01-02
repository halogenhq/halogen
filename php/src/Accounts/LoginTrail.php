<?php

declare(strict_types=1);

namespace Halogen\Accounts;

use Halogen\ActivityLog\ActivityRecorder;
use Halogen\ActivityLog\LoggedEvent;
use Halogen\Http\PanelAccess;
use Halogen\PanelDefinition;
use Halogen\Support\RecordKey;
use Illuminate\Auth\Events\Login;
use Illuminate\Contracts\Foundation\Application;
use Illuminate\Contracts\Session\Session;
use Illuminate\Http\Request;
use Psr\Log\LoggerInterface;

/**
 * Writes each login once to the activity log and to the application's log, for the panel that made it or that the user opens
 * first after one elsewhere. The session keeps whose login a panel told of, for all the panels of its guard.
 *
 * @internal
 */
final readonly class LoginTrail
{
    private const string TOLD = 'halogen.login_told';

    public function __construct(private Application $app, private Request $request, private ActivityRecorder $recorder, private LoggerInterface $log) {}

    public function handle(Login $event): void
    {
        $panel = $this->app->bound(PanelDefinition::class) ? $this->app->make(PanelDefinition::class) : null;
        $id = RecordKey::of($event->user->getAuthIdentifier());
        if ($panel?->guard === $event->guard && $this->app->make(PanelAccess::class)->admits($event->user)) {
            $this->tell($panel, $id);
        } elseif ($this->request->hasSession()) {
            $this->request->session()->forget(self::key($event->guard));
        }
    }

    public function hasTold(PanelDefinition $panel, int|string $actor): bool
    {
        return $this->request->session()->get(self::key($panel->guard)) === (string) $actor;
    }

    public function tell(PanelDefinition $panel, int|string $actor): void
    {
        if ($this->request->hasSession()) {
            self::keep($this->request->session(), $panel->guard, $actor);
        }
        $ip = $this->request->ip();
        $this->log->info('Panel login', ['panel' => $panel->id, 'actor' => $actor, 'ip' => $ip]);
        // The login is done by then, so a log that fails is reported and stops nothing.
        rescue(fn () => $this->recorder->security($panel, LoggedEvent::LoggedIn, $actor, ['ip' => $ip]));
    }

    /** An impersonation puts one who acts in the session, whose own login is over. */
    public static function keep(Session $session, string $guard, int|string $actor): void
    {
        $session->put(self::key($guard), (string) $actor);
    }

    private static function key(string $guard): string
    {
        return self::TOLD.".{$guard}";
    }
}
