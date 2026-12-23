<?php

declare(strict_types=1);

namespace Halogen;

use Closure;
use Halogen\Form\FormDefaults;
use Halogen\I18n\Catalogs;
use Halogen\I18n\Timezone;
use Halogen\Notifications\NotificationSettings;
use Halogen\Schema\DatabaseNotificationsPosition;
use Halogen\Schema\NotificationsPosition;
use Halogen\Tenancy\HasTenants;
use Halogen\Tenancy\Tenant;
use Illuminate\Database\Eloquent\Model;
use Illuminate\Http\Request;
use InvalidArgumentException;
use LogicException;

final class Panel
{
    private string $path;

    private ?string $brandName = null;

    private ?Renderer $renderer = null;

    private ?string $guard = null;

    private ?string $access = null;

    private int $loginRateLimit = 5;

    /** @var class-string<Model&Tenant>|null */
    private ?string $tenant = null;

    /** @var list<class-string<Resource<*>>> */
    private array $resources = [];

    private ?string $locale = null;

    /** @var (Closure(Request): ?string)|null */
    private ?Closure $localeUsing = null;

    /** @var array<string, string> */
    private array $translations = [];

    private ?string $timezone = null;

    /** @var (Closure(Request): ?string)|null */
    private ?Closure $timezoneUsing = null;

    private ?FormDefaults $formDefaults = null;

    private readonly NotificationSettings $notifications;

    private function __construct(private readonly string $id)
    {
        $this->path = $id;
        $this->notifications = new NotificationSettings;
    }

    /** @param string $id In kebab case. The panel is served at `/{id}` unless `path()` says otherwise. */
    public static function make(string $id): self
    {
        if (preg_match('/^[a-z0-9]+(-[a-z0-9]+)*$/D', $id) !== 1) {
            throw new InvalidArgumentException("The panel's ID [{$id}] isn't in kebab case: use lowercase letters and digits between single dashes, such as `admin`.");
        }

        return new self($id);
    }

    public function path(string $path): self
    {
        $this->path = trim($path, '/');

        return $this;
    }

    /** The application's name, unless set. */
    public function brandName(string $name): self
    {
        $this->brandName = $name;

        return $this;
    }

    /** @param class-string<Renderer> $renderer */
    public function renderer(string $renderer): self
    {
        $this->renderer = new $renderer;

        return $this;
    }

    /** The guard of `config/auth.php` that the users log in to. The application's default, unless set. */
    public function guard(string $guard): self
    {
        $this->guard = $guard;

        return $this;
    }

    /** The ability that lets a user in, as `Gate::define()` names it. Only a user whom it allows opens the panel. */
    public function accessFor(string $ability): self
    {
        $this->access = $ability;

        return $this;
    }

    /** How many logins may fail each minute from one network, which many colleagues may share. Five, unless set. */
    public function loginRateLimit(int $perMinute): self
    {
        if ($perMinute < 1) {
            throw new InvalidArgumentException('A login rate limit lets at least one login fail each minute.');
        }
        $this->loginRateLimit = $perMinute;

        return $this;
    }

    /**
     * The model that the panel's users belong to and work under, such as a publication. The panel's pages answer under
     * `/{panel}/{tenant}`, and a tenant that the user doesn't belong to is a 404. The users' model implements
     * {@see HasTenants}.
     *
     * @param  class-string<Model&Tenant>  $model
     */
    public function tenant(string $model): self
    {
        $this->tenant = $model;

        return $this;
    }

    /** @param list<class-string<Resource<*>>> $resources */
    public function resources(array $resources): self
    {
        $this->resources = [...$this->resources, ...$resources];

        return $this;
    }

    /** The panel's language, such as `vi`. The application's, unless set. */
    public function locale(string $locale): self
    {
        $this->locale = $locale;

        return $this;
    }

    /**
     * The language of each request, such as the one that the user chose:
     *
     *     ->localeUsing(fn (Request $request) => $request->user()->locale ?? $request->getPreferredLanguage(['en', 'vi']))
     *
     * The panel's answers null, and a language that has no words in the panel or the application.
     *
     * @param  Closure(Request): ?string  $locale
     */
    public function localeUsing(Closure $locale): self
    {
        $this->localeUsing = $locale;

        return $this;
    }

    /**
     * Replaces Halogen's messages in a language, and names the application's columns there as `validation.attributes.{column}`.
     *
     * @param  string  $path  A JSON file of the messages by their keys, as `resources/lang/en.json` has them.
     */
    public function translations(string $locale, string $path): self
    {
        $this->translations[Catalogs::tag($locale)] = $path;

        return $this;
    }

    /** The IANA time zone that the panel shows its times in, such as `Asia/Ho_Chi_Minh`. The application's, unless set. */
    public function timezone(string $timezone): self
    {
        if (! Timezone::isKnown($timezone)) {
            throw new InvalidArgumentException("The panel's time zone [{$timezone}] isn't in the IANA database.");
        }
        $this->timezone = $timezone;

        return $this;
    }

    /**
     * Each user's own time zone, as in `fn (Request $request) => $request->user()?->timezone`. Null and an unknown one give
     * the panel's.
     *
     * @param  Closure(Request): ?string  $timezone
     */
    public function timezoneUsing(Closure $timezone): self
    {
        $this->timezoneUsing = $timezone;

        return $this;
    }

    /** What each form gives its fields, as in `formDefaults(FormDefaults::make()->withoutSeconds())`. */
    public function formDefaults(FormDefaults $defaults): self
    {
        $this->formDefaults = $defaults;

        return $this;
    }

    /**
     * Shows a bell with the messages that `Notification::sendToDatabase()` keeps for the user in the table of
     * `php artisan make:notifications-table`.
     */
    public function databaseNotifications(): self
    {
        $this->notifications->isStored = true;

        return $this;
    }

    /** How often an open page counts the unread ones. Every 30 seconds, unless set. */
    public function databaseNotificationsPollingInterval(int $seconds): self
    {
        $this->notifications->pollingInterval = $seconds > 0 ? $seconds : throw new InvalidArgumentException('A page polls at most every second. One that never does is `withoutDatabaseNotificationsPolling()`.');

        return $this;
    }

    public function withoutDatabaseNotificationsPolling(): self
    {
        $this->notifications->pollingInterval = null;

        return $this;
    }

    public function databaseNotificationsPosition(DatabaseNotificationsPosition $position): self
    {
        $this->notifications->bell = $position;

        return $this;
    }

    /** Where the toasts show. */
    public function notificationsPosition(NotificationsPosition $position): self
    {
        $this->notifications->toasts = $position;

        return $this;
    }

    /** @internal */
    public function definition(): PanelDefinition
    {
        return new PanelDefinition(
            id: $this->id,
            path: $this->path,
            brandName: $this->brandName,
            renderer: $this->renderer?->bundle()
                ?? throw new LogicException("The [{$this->id}] panel has no renderer: choose one with `renderer()`."),
            guard: $this->guard ?? config()->string('auth.defaults.guard'),
            access: $this->access
                ?? throw new LogicException("The [{$this->id}] panel lets nobody in: name the ability that does with `accessFor()`."),
            loginRateLimit: $this->loginRateLimit,
            tenant: $this->tenant,
            resources: $this->resources,
            locale: $this->locale,
            localeUsing: $this->localeUsing,
            translations: $this->translations,
            timezone: $this->timezone,
            timezoneUsing: $this->timezoneUsing,
            formDefaults: $this->formDefaults,
            notifications: $this->notifications,
        );
    }
}
