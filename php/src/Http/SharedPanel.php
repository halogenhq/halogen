<?php

declare(strict_types=1);

namespace Halogen\Http;

use Closure;
use Halogen\Accounts\EmailVerification;
use Halogen\Accounts\Impersonation;
use Halogen\Accounts\MultiFactor\SecondFactors;
use Halogen\Broadcasting\LivePages;
use Halogen\Broadcasting\ReverbServer;
use Halogen\GlobalSearch\Palette;
use Halogen\I18n\Timezone;
use Halogen\PanelDefinition;
use Halogen\PanelResources;
use Halogen\Runs\UserRuns;
use Halogen\Schema\Absent;
use Halogen\Schema\Auth;
use Halogen\Schema\BroadcastEvent;
use Halogen\Schema\CreatableResource;
use Halogen\Schema\Density;
use Halogen\Schema\Impersonation as ImpersonationSchema;
use Halogen\Schema\Map;
use Halogen\Schema\NavigationBadge;
use Halogen\Schema\Panel;
use Halogen\Schema\PanelTenant;
use Halogen\Schema\PanelUser;
use Halogen\Schema\Sidebar;
use Halogen\Schema\TenantItem;
use Halogen\Schema\TenantMenu;
use Halogen\Schema\UserMenu;
use Halogen\Support\RecordKey;
use Halogen\Tenancy\CurrentTenant;
use Halogen\Tenancy\Membership;
use Halogen\Tenancy\Tenant;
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
    public const array RELOADED = ['navigationBadges', 'unreadDatabaseNotificationsCount', 'databaseNotifications', 'queuedRuns', 'renderHookProps'];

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
        private UserNotifications $notifications,
        private UserRuns $runs,
        private LivePages $live,
        private SecondFactors $factors,
        private Impersonation $impersonation,
        private Palette $palette,
        private RenderHooks $hooks,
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
            brandName: $this->panel->brandName ?? config()->string('app.name'),
            catalogUrl: self::catalogUrl($this->panel, $catalog),
            density: Density::Comfortable,
            formattingLocale: $catalog->locale,
            locale: $catalog->locale,
            loginField: $this->panel->accounts->loginField,
            path: $this->path(),
            sidebar: $this->panel->sidebar->toSchema($request->cookie('sidebar_state') === 'false'),
            timezone: Timezone::current(),
            assetModules: $this->modules->schemas() ?: Absent::Property,
            broadcasting: $isMember && $this->live->isConnected() ? ReverbServer::of($this->panel)?->toSchema("{$this->path()}/broadcasting/auth") ?? Absent::Property : Absent::Property,
            loginUrl: $user === null ? $this->panel->loginUrl() : Absent::Property,
            databaseNotifications: $isMember && $settings->isStored ? $settings->toSchema($this->panel->shell) : Absent::Property,
            globalSearch: $isMember ? $this->palette->toSchema() ?? Absent::Property : Absent::Property,
            hasNavigationBadges: $isMember && $this->navigation->hasBadges($user) ?: Absent::Property,
            notificationsPosition: $settings->toasts ?? Absent::Property,
            renderHooks: $this->hooks->shown($request, $isMember) ?: Absent::Property,
            tenant: $this->panel->tenant === null ? Absent::Property : $this->tenant(),
        );

        /** @var array<string, mixed> $props */
        $props = get_object_vars($panel->jsonSerialize());

        return [
            ...$props,
            ...$this->panel->look->props(),
            ...$this->panel->shell,
            ...($isMember ? ['creatableResources' => self::kept('creatableResources', $this->creatable(...))] : []),
            ...($isMember && ! isset($this->panel->shell['withoutNavigation']) ? ['navigation' => self::kept('navigation', fn (): array => $this->navigation->groups($user))] : []),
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
            ...($this->hooks->computesProps() ? ['renderHookProps' => Inertia::optional(fn (): Map => $isMember ? $this->hooks->props($context->request, $user) : new Map)] : []),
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
        $page = Str::before(Str::after($route->uri().'/', '{tenant}'), '/{');

        return array_values($this->membership->tenants($user)
            ->reject(fn (Model&Tenant $tenant): bool => $tenant->is($current))
            ->map(fn (Model&Tenant $tenant): TenantItem => new TenantItem($tenant->tenantName(), rtrim($this->path($tenant).$page, '/')))
            ->all());
    }

    private function tenant(): ?PanelTenant
    {
        $tenant = $this->tenant->get();

        return $tenant === null ? null : new PanelTenant($tenant->tenantName(), $this->path(), menu: new TenantMenu);
    }

    private function path((Model&Tenant)|null $tenant = null): string
    {
        $tenant ??= $this->tenant->get();
        $path = rtrim("/{$this->panel->path}", '/');

        return $tenant === null ? $path : $path.'/'.rawurlencode((string) RecordKey::of($tenant->getRouteKey()));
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
            if ($resource->isPlaced() && $this->resourceAccess->allows($resource, 'create')) {
                $creatable[] = new CreatableResource($resource->modelLabel(), $this->resources->url($resource, 'create'));
            }
        }

        return $creatable;
    }

    public function user(Authenticatable $user): PanelUser
    {
        $id = RecordKey::of($user->getAuthIdentifier());
        $attribute = fn (string $name): ?string => $user instanceof Model && is_string($value = $user->getAttribute($name)) ? $value : null;

        $accounts = $this->panel->accounts;
        $avatar = $accounts->userAvatar === null ? null : ($accounts->userAvatar)($user);
        if ($avatar !== null && ! SafeUrl::isSafe($avatar)) {
            throw new LogicException('userAvatarUsing() can give only a relative URL, or one whose scheme is http or https.');
        }

        return new PanelUser(
            avatarUrl: $avatar,
            email: $attribute('email'),
            id: $id,
            name: $accounts->userName !== null ? ($accounts->userName)($user) : $attribute('name') ?? $attribute($accounts->loginField) ?? (string) $id,
        );
    }

    public static function catalogUrl(PanelDefinition $panel, Catalog $catalog): string
    {
        return route("halogen.{$panel->id}.lang", ['file' => "{$catalog->locale}.js", 'id' => StaticFile::hash($catalog->module())], absolute: false);
    }
}
