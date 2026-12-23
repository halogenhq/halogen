<?php

declare(strict_types=1);

namespace Halogen;

use Closure;
use Halogen\Accounts\AccountSettings;
use Halogen\ActivityLog\ActivityLogSettings;
use Halogen\Ai\ProgramSettings;
use Halogen\Ai\ServerAddress;
use Halogen\Appearance\Look;
use Halogen\Discussions\DiscussionReason;
use Halogen\Discussions\DiscussionSettings;
use Halogen\Form\FormDefaults;
use Halogen\GlobalSearch\GlobalSearchSettings;
use Halogen\Navigation\Navigation;
use Halogen\Navigation\Sidebar;
use Halogen\Notifications\NotificationSettings;
use Halogen\Plugins\PanelPlugins;
use Halogen\Security\ContentSecurityPolicy;
use Halogen\Security\SessionLock;
use Halogen\Tenancy\Tenant;
use Halogen\Widgets\NoFilters;
use Halogen\Widgets\Placement;
use Halogen\Widgets\Widget;
use Illuminate\Database\Eloquent\Model;
use Illuminate\Http\Request;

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
     * @param  array<string, mixed>  $shell  The panel's props that a setter set, by their names.
     * @param  RendererBundle|null  $renderer  Null for a panel that only programs use.
     * @param  string  $filesDisk  Where an upload waits for its save.
     * @param  int  $exportsRetention  In days.
     * @param  (Closure(Request): ?string)|null  $localeUsing
     * @param  array<string, string>  $translations  The path of each language's.
     * @param  (Closure(Request): ?string)|null  $timezoneUsing
     * @param  int|null  $collaborationDrafts  How long one stays that nobody edits, in days. Null keeps none.
     * @param  list<DiscussionReason>  $discussionMail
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
        public bool $savesViews,
        public PanelPlugins $plugins,
        public Look $look,
        public bool $isBroadcasting,
        public ProgramSettings $programs,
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

    public function url(string $path = ''): string
    {
        return url(trim("{$this->path}/{$path}", '/'));
    }

    /** As the panel's clients know it, whichever host the request names. */
    public function serverUrl(string $path = ''): string
    {
        return ServerAddress::url("{$this->path}/{$path}");
    }

    /** @return class-string|null Null where the guard's provider names none. */
    public function userModel(): ?string
    {
        $provider = config("auth.guards.{$this->guard}.provider");
        $model = is_string($provider) ? config("auth.providers.{$provider}.model") : null;

        return is_string($model) && class_exists($model) ? $model : null;
    }

    /** Where a guest logs in. A panel without a login page leaves it to the application's, which the panel's own URL leads to. */
    public function loginUrl(): string
    {
        return $this->url($this->accounts->login === null ? '' : 'login');
    }
}
