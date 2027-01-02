<?php

declare(strict_types=1);

namespace Halogen\Accounts;

use Carbon\CarbonImmutable;
use Halogen\Events\OtherDevicesLoggedOut;
use Halogen\Http\PanelGuard;
use Halogen\PanelDefinition;
use Halogen\Schema\Absent;
use Halogen\Schema\Device;
use Halogen\Schema\DevicesState;
use Halogen\Support\ConfiguredNumber;
use Halogen\Support\Dispatch;
use Illuminate\Contracts\Auth\Authenticatable;
use Illuminate\Database\DatabaseManager;
use Illuminate\Database\Query\Builder;
use Illuminate\Http\Request;
use SensitiveParameter;

/**
 * Where a user is logged in, as the sessions in the database tell.
 *
 * @internal
 */
final readonly class Devices
{
    private const int SHOWN = 50;

    public function __construct(private PanelDefinition $panel, private PanelGuard $guard, private PasswordConfirmation $passwords, private Impersonation $impersonation, private DatabaseManager $databases) {}

    /** Null where the profile has no section: it could neither list the devices nor log any out. */
    public function state(Request $request, Authenticatable $user, string $logoutUrl): ?DevicesState
    {
        if (! $this->panel->accounts->hasDevices || ! $this->guard->isSession() || $this->impersonation->isActive($request)) {
            return null;
        }
        $hasPassword = $this->passwords->hasPassword($user);
        if (! $this->canList() && ! $hasPassword) {
            return null;
        }
        [$items, $more] = $this->canList() ? $this->items($request, $user) : [null, 0];

        return new DevicesState($items ?? Absent::Property, $hasPassword ? $logoutUrl : Absent::Property, $more ?: Absent::Property);
    }

    public function logOutOthers(Request $request, Authenticatable $user, #[SensitiveParameter] string $password): void
    {
        $this->guard->guard()->logoutOtherDevices($password);
        $request->session()->regenerate(destroy: true);
        $this->forgetOthers($request, $user);
        Dispatch::event(new OtherDevicesLoggedOut($this->panel->id, $this->guard->guard()->id(), $request->ip()));
    }

    /** Laravel ends the other sessions by their password's hash, and leaves their rows. */
    public function forgetOthers(Request $request, Authenticatable $user): void
    {
        if ($this->canList()) {
            $this->others($request, $user)->delete();
        }
    }

    // A row holds the ID of the user of the default guard, whatever its provider.
    private function canList(): bool
    {
        return config('session.driver') === 'database' && $this->panel->accounts->ownsSessions;
    }

    /** @return array{list<Device>, int} */
    private function items(Request $request, Authenticatable $user): array
    {
        $since = CarbonImmutable::now()->subMinutes(ConfiguredNumber::of('session.lifetime', 120))->getTimestamp();
        $others = $this->others($request, $user)->where('last_activity', '>', $since);
        $rows = (clone $others)->orderByDesc('last_activity')->limit(self::SHOWN - 1)->get(['ip_address', 'user_agent', 'last_activity']);
        $items = [self::device((string) $request->userAgent(), $request->ip(), CarbonImmutable::now(), true)];
        foreach ($rows as $row) {
            /** @var object{ip_address: ?string, user_agent: ?string, last_activity: int|string} $row */
            $items[] = self::device((string) $row->user_agent, $row->ip_address, CarbonImmutable::createFromTimestampUTC($row->last_activity), false);
        }
        $more = count($rows) < self::SHOWN - 1 ? 0 : $others->count() - count($rows);

        return [$items, max(0, $more)];
    }

    private static function device(string $agent, ?string $ip, CarbonImmutable $activeAt, bool $isCurrent): Device
    {
        $read = UserAgent::read($agent);

        return new Device($isCurrent, $activeAt->utc()->format('Y-m-d\TH:i:s\Z'), $read->browser ?? Absent::Property, $ip ?? Absent::Property, $read->kind ?? Absent::Property, $read->system ?? Absent::Property);
    }

    private function others(Request $request, Authenticatable $user): Builder
    {
        $connection = config('session.connection');

        return $this->databases->connection(is_string($connection) ? $connection : null)->table(config()->string('session.table', 'sessions'))
            ->useWritePdo()
            ->where('user_id', $user->getAuthIdentifier())
            ->where('id', '!=', $request->session()->getId());
    }
}
