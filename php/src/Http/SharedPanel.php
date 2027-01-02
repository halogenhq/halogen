<?php

declare(strict_types=1);

namespace Halogen\Http;

use Closure;
use Halogen\Accounts\EmailVerification;
use Halogen\Accounts\IdleLogin;
use Halogen\Accounts\Impersonation;
use Halogen\Accounts\MultiFactor\SecondFactors;
use Halogen\Accounts\PasswordConfirmation;
use Halogen\Assistant\AssistantAccess;
use Halogen\Broadcasting\LivePages;
use Halogen\Broadcasting\ReverbServer;
use Halogen\GlobalSearch\Palette;
use Halogen\I18n\FormattingLocale;
use Halogen\I18n\Timezone;
use Halogen\I18n\Words;
use Halogen\PanelDefinition;
use Halogen\PanelResources;
use Halogen\Runs\UserRuns;
use Halogen\Schema\Absent;
use Halogen\Schema\AssistantPanel;
use Halogen\Schema\Auth;
use Halogen\Schema\BroadcastEvent;
use Halogen\Schema\CreatableResource;
use Halogen\Schema\Density;
use Halogen\Schema\ErrorNotification;
use Halogen\Schema\Impersonation as ImpersonationSchema;
use Halogen\Schema\Map;
use Halogen\Schema\NavigationBadge;
use Halogen\Schema\Panel;
use Halogen\Schema\PanelTenant;
use Halogen\Schema\PanelUser;
use Halogen\Schema\Sidebar;
use Halogen\Schema\TenantItem;
use Halogen\Schema\UserMenu;
use Halogen\Screens\ScreensNavigation;
use Halogen\Support\RecordKey;
use Halogen\Tenancy\CurrentTenant;
use Halogen\Tenancy\HasCurrentTenantLabel;
use Halogen\Tenancy\HasTenantAvatar;
use Halogen\Tenancy\Membership;
use Halogen\Tenancy\Tenant;
use Halogen\UserNames;
use Illuminate\Contracts\Auth\Authenticatable;
use Illuminate\Database\Eloquent\Model;
use Illuminate\Http\Request;
use Illuminate\Routing\Route;
use Illuminate\Support\Facades\Auth as Guard;
use Illuminate\Support\Str;
use Inertia\Inertia;
use Inertia\OnceProp;
use Inertia\ProvidesInertiaProperties;
use Inertia\RenderContext;
use LogicException;

/**
 * The props of every page.
 *
 * @internal
 */
final readonly class SharedPanel implements ProvidesInertiaProperties
{
    /** What a page reloads by itself, whatever the page. */
    public const array RELOADED = ['navigationBadges', 'unreadDatabaseNotificationsCount', 'databaseNotifications', 'queuedRuns', 'pageHookProps', 'renderHookProps'];

    public function __construct(
        private PanelDefinition $panel,
        private PanelResources $resources,
        private PanelAccess $access,
        private ResourceAccess $resourceAccess,
        private PanelNavigation $navigation,
        private AssetModules $modules,
        private CurrentTenant $tenant,
        private Membership $membership,
        private EmailVerification $verification,
        private PasswordConfirmation $confirmation,
        private UserNotifications $notifications,
        private UserRuns $runs,
        private LivePages $live,
        private PanelHome $home,
        private SecondFactors $factors,
        private Impersonation $impersonation,
        private IdleLogin $idle,
        private Palette $palette,
        private RenderHooks $hooks,
        private AssistantAccess $assistantAccess,
        private ScreensNavigation $screens,
    ) {}

    public function auth(Request $request): Auth
    {
        $user = Guard::user();
        $stopUrl = $this->impersonation->stopUrl($request);

        return new Auth($user === null ? null : $this->user($user), $stopUrl === null ? Absent::Property : new ImpersonationSchema($stopUrl));
    }

    /**
     * The browser keeps the sidebar, what the user may create and the user menu from page to page. The key of each names its
     * contents, so that a role that changed shows on the next visit.
     *
     * @return array<string, mixed>
     */
    public function panel(Request $request): array
    {
        $catalog = Catalog::current();
        $user = Guard::user();
        $isMember = $user !== null && $this->isMember($request, $user);
        $settings = $this->panel->notifications;

        $panel = new Panel(
            brandName: $this->panel->brand(),
            catalogUrl: self::catalogUrl($this->panel, $catalog),
            density: Density::Comfortable,
            formattingLocale: FormattingLocale::current(),
            locale: $catalog->locale,
            loginField: $this->panel->accounts->loginField,
            path: $this->path(),
            sidebar: $this->panel->sidebar->toSchema(match ($request->cookie('sidebar_state')) {
                'false' => true,
                'true' => false,
                default => null,
            }),
            timezone: Timezone::current(),
            assetModules: $this->modules->schemas() ?: Absent::Property,
            assistant: $isMember ? $this->assistant($request, $user) : Absent::Property,
            broadcasting: $isMember && $this->live->isConnected() ? ReverbServer::of($this->panel)?->toSchema("{$this->path()}/broadcasting/auth") ?? Absent::Property : Absent::Property,
            errorNotifications: $this->errorNotifications(),
            homeLabel: $isMember ? $this->home->label() : Absent::Property,
            homeUrl: $this->home->prop($isMember ? $user : null),
            idleTimeout: $isMember ? $this->panel->accounts->idleSeconds ?? Absent::Property : Absent::Property,
            locales: count($this->panel->languages->offered) > 1 ? $this->panel->languages->offered : Absent::Property,
            loginSecondsLeft: $isMember ? $this->idle->loginSecondsLeft($request) ?? Absent::Property : Absent::Property,
            loginUrl: $user === null ? $this->panel->loginUrl() : Absent::Property,
            databaseNotifications: $isMember && $settings->isStored ? $settings->toSchema($this->panel->shell) : Absent::Property,
            globalSearch: $isMember ? $this->palette->toSchema() ?? Absent::Property : Absent::Property,
            hasNavigationBadges: $isMember && $this->navigation->hasBadges($user) ?: Absent::Property,
            hasSavedViews: $isMember && $this->panel->savesViews ?: Absent::Property,
            notificationsPosition: $settings->toasts ?? Absent::Property,
            passwordConfirmationUrl: $isMember ? $this->confirmation->url() : Absent::Property,
            renderHooks: $this->hooks->shown($request, $isMember) ?: Absent::Property,
            reportsActivity: $isMember && $this->idle->isCounted() ?: Absent::Property,
            tenant: $this->panel->tenant === null ? Absent::Property : $this->tenant($isMember ? $user : null),
            withoutErrorNotifications: ! $this->panel->serving->hasErrorNotifications ?: Absent::Property,
        );

        /** @var array<string, mixed> $props */
        $props = get_object_vars($panel->jsonSerialize());

        return [
            ...$props,
            ...$this->panel->look->props(),
            ...$this->panel->shell,
            ...($isMember ? ['creatableResources' => self::kept('creatableResources', $this->creatable(...))] : []),
            ...(($isMember || $user === null && $this->panel->accounts->admitsGuests) && ! isset($this->panel->shell['withoutNavigation']) ? ['navigation' => self::kept('navigation', fn (): array => [...$this->navigation->groups($user), ...($isMember ? $this->screens->groups($request) : [])])] : []),
            ...($user === null ? [] : ['userMenu' => self::kept('userMenu', fn (): UserMenu => $isMember ? $this->navigation->userMenu($user) : new UserMenu)]),
        ];
    }

    /**
     * The sidebar's badges, the bell's and the queued runs', for a user whom the page knows by then.
     *
     * @return array<string, mixed>
     */
    public function toInertiaProperties(RenderContext $context): array
    {
        $user = Guard::user();
        $isMember = $user !== null && $this->isMember($context->request, $user);

        return [
            'navigationBadges' => LivePages::live(Inertia::optional($this->navigationBadges(...)), $isMember ? $this->live->ofNavigation() : []),
            ...($isMember && $this->hooks->computesProps(aboveContent: true) ? ['pageHookProps' => fn (): Map => $this->hooks->props($context, $user, aboveContent: true)] : []),
            ...($this->hooks->computesProps(aboveContent: false) ? ['renderHookProps' => Inertia::optional(fn (): Map => $isMember ? $this->hooks->props($context, $user, aboveContent: false) : new Map)] : []),
            ...($isMember && $this->panel->notifications->isStored ? [
                'unreadDatabaseNotificationsCount' => LivePages::live(fn (): ?int => $this->notifications->unread($user), $this->live->ofUser($user, BroadcastEvent::HalogenNotification), null),
                'databaseNotifications' => $this->notifications->page($user, $context->request),
                'queuedRuns' => LivePages::live($this->runs->shown(...), $this->live->ofUser($user, BroadcastEvent::HalogenQueuedRun), null),
            ] : []),
        ];
    }

    /**
     * The user's other tenants, each with the page that the user is on, up to the record that only this tenant has.
     *
     * @return list<TenantItem>
     */
    public function tenants(Request $request): array
    {
        [$current, $user, $route] = [$this->tenant->get(), Guard::user(), $request->route()];
        if ($current === null || $user === null || ! $route instanceof Route) {
            return [];
        }
        $uri = $route->uri().'/';
        $page = $this->panel->tenancy->domain === null ? Str::after($uri, '{tenant}') : Str::after("/{$uri}", rtrim("/{$this->panel->path}", '/'));
        $page = rtrim(Str::before($page, '/{'), '/');
        $shown = $route->parameter('resource');
        $shown = is_string($shown) ? $this->resources->get($shown) : null;
        // A page with a value may have none before it, and then the other tenant's home is nearest.
        if ($shown instanceof PageResource && $shown->hasValues() && ! array_any($this->resources->pages(), fn (PageResource $one): bool => $one->declaredPath() === $shown->address()->above()[0])) {
            $page = '';
        }

        return array_values($this->membership->tenants($user)
            ->reject(fn (Model&Tenant $tenant): bool => $tenant->is($current) || ! $this->panel->tenancy->hasAddress($tenant))
            ->map(fn (Model&Tenant $tenant): TenantItem => new TenantItem($tenant->tenantName(), $this->panel->tenantUrl($tenant, $page, isAbsolute: false), $this->avatar($tenant)))
            ->all());
    }

    private function assistant(Request $request, Authenticatable $user): AssistantPanel|Absent
    {
        $assistant = $this->panel->assistant;

        return $assistant === null || ! $this->assistantAccess->admits($request, $user) ? Absent::Property : new AssistantPanel(
            "{$this->path()}/assistant/conversations",
            canShareScreens: $this->panel->keepsScreens && $this->assistantAccess->sharesScreens() ?: Absent::Property,
            description: $assistant->description ?? Absent::Property,
            keyBindings: $assistant->keyBindings,
            screensUrl: $this->panel->keepsScreens ? "{$this->path()}/screens" : Absent::Property,
            suggestions: $assistant->suggestionsFor($user) ?: Absent::Property,
        );
    }

    private function tenant(?Authenticatable $user): ?PanelTenant
    {
        $tenant = $this->tenant->get();
        if ($tenant === null) {
            return null;
        }

        return new PanelTenant(
            $tenant->tenantName(),
            // The root of a host of its own.
            $this->path() ?: '/',
            avatarUrl: $this->avatar($tenant),
            label: ($tenant instanceof HasCurrentTenantLabel ? $tenant->currentTenantLabel() : null) ?? Absent::Property,
            menu: $user !== null && $this->panel->tenancy->hasMenu ? $this->navigation->tenantMenu($user, $tenant) : Absent::Property,
        );
    }

    private function avatar(Model&Tenant $tenant): string|Absent
    {
        $avatar = $tenant instanceof HasTenantAvatar ? $tenant->tenantAvatarUrl() : null;

        return $avatar === null || SafeUrl::isWeb($avatar) ? $avatar ?? Absent::Property : throw new LogicException($tenant::class.'::tenantAvatarUrl() can give only a relative URL, or one whose scheme is http or https.');
    }

    /** @return Map<ErrorNotification>|Absent */
    private function errorNotifications(): Map|Absent
    {
        $worded = array_map(
            fn (array $words): ErrorNotification => new ErrorNotification(Words::text($words[0]), $words[1] === null ? Absent::Property : Words::text($words[1])),
            $this->panel->serving->errors,
        );

        return $worded === [] ? Absent::Property : new Map($worded);
    }

    private function path(): string
    {
        $tenant = $this->tenant->get();
        $path = rtrim("/{$this->panel->path}", '/');

        return $tenant === null ? $path : $path.$this->panel->tenancy->path(rawurlencode($this->panel->tenancy->keyOf($tenant)));
    }

    /**
     * The badges of the sidebar's items, by their URLs.
     *
     * @return Map<NavigationBadge>
     */
    private function navigationBadges(): Map
    {
        $user = Guard::user();

        return $user !== null && $this->isMember(request(), $user) ? $this->navigation->badges($user) : new Map;
    }

    private function isMember(Request $request, Authenticatable $user): bool
    {
        return $this->access->admits($user) && ! $this->verification->holds($user) && ! $this->factors->awaitsChallenge($request, $user) && ! $this->factors->awaitsSetUp($user) && ($this->panel->tenant === null || $this->tenant->get() !== null);
    }

    private static function kept(string $name, Closure $of): OnceProp
    {
        $value = $of();

        return Inertia::once(fn (): mixed => $value)->as("halogen.{$name}.".hash('xxh128', json_encode($value, JSON_THROW_ON_ERROR)));
    }

    /** @return list<CreatableResource> */
    private function creatable(): array
    {
        $creatable = [];
        foreach ($this->resources->all() as $resource) {
            // The list draws the modal that a simple resource creates in.
            if ($resource->isPlaced() && $this->resourceAccess->allows($resource, 'create') && (! $resource->isSimple() || $this->resourceAccess->allows($resource, 'viewAny'))) {
                $creatable[] = new CreatableResource($resource->modelLabel(), $this->resources->url($resource, 'create'));
            }
        }

        return $creatable;
    }

    public function user(Authenticatable $user): PanelUser
    {
        $userAvatar = $this->panel->accounts->userAvatar;
        $avatar = $userAvatar === null ? null : $userAvatar($user);
        if ($avatar !== null && ! SafeUrl::isSafe($avatar)) {
            throw new LogicException('userAvatarUsing() can give only a relative URL, or one whose scheme is http or https.');
        }

        $email = $user instanceof Model ? $user->getAttribute('email') : null;

        return new PanelUser(
            avatarUrl: $avatar,
            email: is_string($email) ? $email : null,
            id: RecordKey::of($user->getAuthIdentifier()),
            name: (new UserNames($this->panel))->of($user),
        );
    }

    public static function catalogUrl(PanelDefinition $panel, Catalog $catalog): string
    {
        return route("halogen.{$panel->id}.lang", ['file' => "{$catalog->locale}.js", 'id' => StaticFile::hash($catalog->module())], absolute: false);
    }
}
