<?php

declare(strict_types=1);

namespace Halogen;

use Closure;
use Halogen\Accounts\AccountSettings;
use Halogen\ActivityLog\ActivityLogSettings;
use Halogen\Ai\ProgramSettings;
use Halogen\Ai\ServerAddress;
use Halogen\Appearance\Look;
use Halogen\Assistant\Assistant;
use Halogen\Discussions\DiscussionReason;
use Halogen\Discussions\DiscussionSettings;
use Halogen\Form\FormDefaults;
use Halogen\GlobalSearch\GlobalSearchSettings;
use Halogen\I18n\LanguageSettings;
use Halogen\Navigation\Navigation;
use Halogen\Navigation\Sidebar;
use Halogen\Notifications\NotificationSettings;
use Halogen\Plugins\PanelPlugins;
use Halogen\Security\ContentSecurityPolicy;
use Halogen\Security\SessionLock;
use Halogen\Tenancy\Tenant;
use Halogen\Tenancy\TenantSettings;
use Halogen\Widgets\NoFilters;
use Halogen\Widgets\Placement;
use Halogen\Widgets\Widget;
use Illuminate\Database\Eloquent\Model;
use Illuminate\Http\Request;
use Illuminate\Support\Facades\URL;
use Illuminate\Support\Str;

/**
 * What a panel's builder set, which its requests read.
 *
 * @internal
 */
final readonly class PanelDefinition
{
    /**
     * @param  string  $path  Without slashes around it, and empty at the root.
     * @param  class-string<Renderer>|null  $rendererClass
     * @param  class-string<Model&Tenant>|null  $tenant
     * @param  list<class-string<Resource<*>>>  $resources
     * @param  list<class-string<PanelPage>>  $pages
     * @param  list<AssetModule>  $assetModules
     * @param  list<class-string<Widget<NoFilters>>|Placement<NoFilters>>  $widgets
     * @param  bool  $needsHome  Whether the application adds one of the widgets, and not a plugin alone.
     * @param  array<string, mixed>  $shell  The panel's props that a setter set, by their names.
     * @param  RendererBundle|null  $renderer  Null for a panel that only programs use.
     * @param  string  $filesDisk  Where an upload waits for its save.
     * @param  int  $exportsRetention  In days.
     * @param  (Closure(Request): ?string)|null  $localeUsing
     * @param  array<string, string>  $translations  The path of each language's.
     * @param  (Closure(Request): ?string)|null  $timezoneUsing
     * @param  int|null  $collaborationDrafts  How long one stays that nobody edits, in days. Null keeps none.
     * @param  list<DiscussionReason>  $discussionMail
     * @param  list<string>  $discovers  The directories whose resources and pages are among the panel's.
     */
    public function __construct(
        public string $id,
        public string $path,
        public ?string $brandName,
        public ?RendererBundle $renderer,
        public ?string $rendererClass,
        public string $guard,
        public string $access,
        public int $loginRateLimit,
        public ?string $tenant,
        public array $resources,
        public array $pages,
        public Navigation $navigation,
        public Sidebar $sidebar,
        public array $assetModules,
        public PanelExtensions $extensions,
        public array $shell,
        public string $filesDisk,
        public int $exportsRetention,
        public ?string $locale,
        public ?Closure $localeUsing,
        public array $translations,
        public ?string $timezone,
        public ?Closure $timezoneUsing,
        public ?FormDefaults $formDefaults,
        public AccountSettings $accounts,
        public NotificationSettings $notifications,
        public GlobalSearchSettings $globalSearch,
        public ?ActivityLogSettings $activityLog,
        public array $widgets,
        public bool $needsHome,
        public bool $savesViews,
        public PanelPlugins $plugins,
        public Look $look,
        public bool $isBroadcasting,
        public Serving $serving,
        public TenantSettings $tenancy,
        public LanguageSettings $languages,
        public ProgramSettings $programs,
        public ?Assistant $assistant,
        public bool $keepsScreens,
        public bool $hasReadinessRoute,
        public RedirectPage $createPageRedirect,
        public RedirectPage $editPageRedirect,
        public ?int $collaborationDrafts,
        public ?DiscussionSettings $discussions,
        public array $discussionMail,
        public ContentSecurityPolicy $contentSecurityPolicy,
        public ?SessionLock $sessionLock,
        public bool $encryptsHistory,
        public bool $allowsPublicFilesDisk,
        public ?int $maxPendingUploadBytes,
        public bool $rendersOnServer,
        public array $discovers,
    ) {}

    public function info(): PanelInfo
    {
        return new PanelInfo($this->id, $this->path, $this->guard, $this->tenant, $this->resources, $this->pages);
    }

    /** @return array<string, string> The directories that the panel serves, by their namespaces under `/vendor`. */
    public function packages(): array
    {
        $packages = array_map(fn (Theme $theme): string => $theme->directory, $this->look->presets);
        foreach ($this->assetModules as $module) {
            if ($module->directory !== null) {
                $packages[$module->namespace()] = $module->directory;
            }
        }

        return $packages;
    }

    public function brand(): string
    {
        return $this->brandName ?? config()->string('app.name');
    }

    /** The host that the panel's own pages answer on, where not every host does. */
    public function host(): ?string
    {
        return $this->serving->domain ?? ($this->tenancy->domain === null ? null : (string) parse_url(config()->string('app.url'), PHP_URL_HOST));
    }

    /** What tells the panel from the others by its address, which two panels on two hosts may share the path of. */
    public function address(): string
    {
        return Str::lower($this->serving->domain ?? '')."/{$this->path}";
    }

    /** The URL of one of the panel's own pages, outside every tenant. */
    public function url(string $path = ''): string
    {
        $path = trim("{$this->path}/{$path}", '/');
        $host = $this->host();
        if ($host === null) {
            return url($path);
        }
        $port = request()->getPort();

        return rtrim(URL::formatScheme().$host.(in_array($port, [80, 443, null], true) ? '' : ":{$port}")."/{$path}", '/');
    }

    /** Whether the URL is of the panel, on a tenant's own host too. */
    public function has(string $url): bool
    {
        $page = Str::before($url, '?').'/';
        if (str_starts_with($page, rtrim($this->url(), '/').'/')) {
            return true;
        }
        $parts = parse_url($page);
        $pattern = $this->tenancy->domain === null ? null : '/^'.str_replace('\{tenant\}', '[A-Za-z0-9_-]+', preg_quote($this->tenancy->domain, '/')).'$/iD';

        return $pattern !== null && is_array($parts) && in_array($parts['scheme'] ?? '', ['http', 'https'], true) && preg_match($pattern, $parts['host'] ?? '') === 1
            && str_starts_with($parts['path'] ?? '/', rtrim("/{$this->path}", '/').'/');
    }

    /** The URL of a tenant's page, by its path under the tenant. */
    public function tenantUrl(Model $tenant, string $path = '', bool $isAbsolute = true): string
    {
        $home = route("halogen.{$this->id}.dashboard", ['tenant' => $this->tenancy->keyOf($tenant)], $isAbsolute || $this->tenancy->domain !== null);

        return $path === '' ? $home : rtrim($home, '/').'/'.ltrim($path, '/');
    }

    /** As the panel's clients know it, whichever host the request names. */
    public function serverUrl(string $path = ''): string
    {
        return ServerAddress::url("{$this->path}/{$path}", $this->serving->domain);
    }

    /** As the clients of a tenant know it. */
    public function tenantServerUrl(Model $tenant, string $path): string
    {
        $key = $this->tenancy->keyOf($tenant);

        return $this->tenancy->domain === null
            ? $this->serverUrl(ltrim($this->tenancy->path(rawurlencode($key)), '/')."/{$path}")
            : ServerAddress::url("{$this->path}/{$path}", str_replace('{tenant}', $key, $this->tenancy->domain));
    }

    /** The host that the tenants' pages answer on, with `{tenant}` where each has its own. */
    public function tenantHost(): ?string
    {
        return $this->tenancy->domain ?? $this->serving->domain;
    }

    /** @return class-string|null Null where the guard's provider names none. */
    public function userModel(): ?string
    {
        $model = config("auth.providers.{$this->userProvider()}.model");

        return is_string($model) && class_exists($model) ? $model : null;
    }

    /** The provider of `config/auth.php` that the users come from, which panels with other guards may share. */
    public function userProvider(): string
    {
        $provider = config("auth.guards.{$this->guard}.provider");

        return is_string($provider) ? $provider : $this->guard;
    }

    /** Where a guest logs in. A panel without a login page leaves it to the application's, which the panel's own URL leads to. */
    public function loginUrl(): string
    {
        return $this->url($this->accounts->login === null ? '' : 'login');
    }
}
