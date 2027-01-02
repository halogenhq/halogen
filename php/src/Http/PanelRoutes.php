<?php

declare(strict_types=1);

namespace Halogen\Http;

use Closure;
use Halogen\Accounts\MultiFactorAuthenticationProvider;
use Halogen\Ai\OAuth\ConsentController;
use Halogen\Ai\OAuth\OAuthRoutes;
use Halogen\Ai\OAuth\RefuseImpersonator;
use Halogen\Api\ApiRoutes;
use Halogen\Api\Middleware\RefuseOtherHosts;
use Halogen\Cluster;
use Halogen\CustomPage;
use Halogen\Dashboard;
use Halogen\Discussions\DiscussionAccess;
use Halogen\FormPage;
use Halogen\Http\Controllers\AccessTokenController;
use Halogen\Http\Controllers\ActionController;
use Halogen\Http\Controllers\ActionFileController;
use Halogen\Http\Controllers\ActivityController;
use Halogen\Http\Controllers\ActivityExportController;
use Halogen\Http\Controllers\ActivityRestoreController;
use Halogen\Http\Controllers\AiClientController;
use Halogen\Http\Controllers\AnswerController;
use Halogen\Http\Controllers\BroadcastingController;
use Halogen\Http\Controllers\BulkActionController;
use Halogen\Http\Controllers\BundleController;
use Halogen\Http\Controllers\CalledScreenController;
use Halogen\Http\Controllers\CatalogController;
use Halogen\Http\Controllers\ClusterController;
use Halogen\Http\Controllers\CollaborationController;
use Halogen\Http\Controllers\ConfirmPasswordController;
use Halogen\Http\Controllers\ConversationController;
use Halogen\Http\Controllers\CspReportController;
use Halogen\Http\Controllers\DashboardController;
use Halogen\Http\Controllers\DashboardLayoutController;
use Halogen\Http\Controllers\DatabaseNotificationController;
use Halogen\Http\Controllers\DiscussionController;
use Halogen\Http\Controllers\EditorController;
use Halogen\Http\Controllers\EmailChangeController;
use Halogen\Http\Controllers\EmailVerificationController;
use Halogen\Http\Controllers\ExportController;
use Halogen\Http\Controllers\FileController;
use Halogen\Http\Controllers\FormStateController;
use Halogen\Http\Controllers\GlobalSearchController;
use Halogen\Http\Controllers\HomeController;
use Halogen\Http\Controllers\IdleController;
use Halogen\Http\Controllers\ImpersonationController;
use Halogen\Http\Controllers\ImportController;
use Halogen\Http\Controllers\ListController;
use Halogen\Http\Controllers\LocaleController;
use Halogen\Http\Controllers\LoginController;
use Halogen\Http\Controllers\LogoutController;
use Halogen\Http\Controllers\ManifestController;
use Halogen\Http\Controllers\MultiFactorAuthenticationController;
use Halogen\Http\Controllers\MultiFactorChallengeController;
use Halogen\Http\Controllers\OptionFormController;
use Halogen\Http\Controllers\OptionsController;
use Halogen\Http\Controllers\PackageFileController;
use Halogen\Http\Controllers\PageController;
use Halogen\Http\Controllers\PasskeyLoginController;
use Halogen\Http\Controllers\PasswordConfirmationStatusController;
use Halogen\Http\Controllers\PasswordResetController;
use Halogen\Http\Controllers\PeekController;
use Halogen\Http\Controllers\ProfileController;
use Halogen\Http\Controllers\QueuedRunController;
use Halogen\Http\Controllers\ReadinessController;
use Halogen\Http\Controllers\RegistrationController;
use Halogen\Http\Controllers\RelationManagerController;
use Halogen\Http\Controllers\RelationPageController;
use Halogen\Http\Controllers\ResourceController;
use Halogen\Http\Controllers\SavedViewController;
use Halogen\Http\Controllers\SavedViewLinkController;
use Halogen\Http\Controllers\ScreenController;
use Halogen\Http\Controllers\SelectTableController;
use Halogen\Http\Controllers\SocialLoginController;
use Halogen\Http\Controllers\TenantBillingController;
use Halogen\Http\Controllers\ThemeController;
use Halogen\Http\Controllers\TransferOptionsController;
use Halogen\Http\Controllers\UndoController;
use Halogen\Http\Controllers\UploadController;
use Halogen\Http\Middleware\AdmitMember;
use Halogen\Http\Middleware\AuthenticateSession;
use Halogen\Http\Middleware\AuthorizePage;
use Halogen\Http\Middleware\BindParent;
use Halogen\Http\Middleware\BindRelationManager;
use Halogen\Http\Middleware\CompressResponse;
use Halogen\Http\Middleware\ConfirmBeforeFactorChange;
use Halogen\Http\Middleware\EncryptCookies;
use Halogen\Http\Middleware\EndIdleLogin;
use Halogen\Http\Middleware\EndRefusedImpersonation;
use Halogen\Http\Middleware\HandlePanelRequests;
use Halogen\Http\Middleware\IdentifyTenant;
use Halogen\Http\Middleware\KeepPageOfEndedSession;
use Halogen\Http\Middleware\NameImpersonator;
use Halogen\Http\Middleware\PreventRequestForgery;
use Halogen\Http\Middleware\RedirectMember;
use Halogen\Http\Middleware\RefuseCutForm;
use Halogen\Http\Middleware\RequireSecondFactor;
use Halogen\Http\Middleware\RequireSecondFactorSetUp;
use Halogen\Http\Middleware\RequireTenantSubscription;
use Halogen\Http\Middleware\RequireVerifiedEmail;
use Halogen\Http\Middleware\SendContentSecurityPolicy;
use Halogen\Http\Middleware\ServePanel;
use Halogen\Http\Middleware\StartSession;
use Halogen\Http\Middleware\TellLogin;
use Halogen\Http\Middleware\UseLocale;
use Halogen\Http\Pages\OfRecord;
use Halogen\Mcp\McpRoutes;
use Halogen\Page;
use Halogen\PanelDefinition;
use Halogen\PanelPage;
use Halogen\PanelResources;
use Halogen\Relations\RelationManagers;
use Halogen\Resource;
use Halogen\Table\Lens;
use Illuminate\Contracts\Container\Container;
use Illuminate\Cookie\Middleware\AddQueuedCookiesToResponse;
use Illuminate\Database\Eloquent\Model;
use Illuminate\Foundation\Http\Middleware\HandlePrecognitiveRequests;
use Illuminate\Foundation\Http\Middleware\PreventStaleDatabaseReads;
use Illuminate\Routing\Middleware\SubstituteBindings;
use Illuminate\Routing\Middleware\ThrottleRequests;
use Illuminate\Routing\Route;
use Illuminate\Routing\Router;
use Illuminate\Routing\RouteRegistrar;
use Illuminate\View\Middleware\ShareErrorsFromSession;

/** @internal */
final readonly class PanelRoutes
{
    private const string ULID = '[0-9A-Za-z]{26}';

    // Never the host's `web` group. Its own Inertia middleware would set another asset version, and answer every visit
    // to the panel with a 409.
    private const array STACK = [
        CompressResponse::class,
        SendContentSecurityPolicy::class,
        EncryptCookies::class,
        AddQueuedCookiesToResponse::class,
        StartSession::class,
        // Before anything reads the user.
        PreventStaleDatabaseReads::class,
        ShareErrorsFromSession::class,
        AuthenticateSession::class,
        EndRefusedImpersonation::class,
        EndIdleLogin::class,
        TellLogin::class,
        // Around the answer to a refusal, which the activity log keeps.
        NameImpersonator::class,
        UseLocale::class,
        KeepPageOfEndedSession::class,
        // Outside the checks after it, whose refusals it answers.
        HandlePanelRequests::class,
        RefuseCutForm::class,
        PreventRequestForgery::class,
        SubstituteBindings::class,
    ];

    private const string PASSKEY_ENDPOINTS = 'halogen.passkey-endpoints';

    public function __construct(private Router $router, private Container $container, private RelationManagers $managers, private ApiRoutes $api, private OAuthRoutes $oauth, private McpRoutes $mcp) {}

    public function group(PanelDefinition $panel): void
    {
        $this->router->middlewareGroup("halogen.{$panel->id}", [ServePanel::class.":{$panel->id}", ...self::STACK, ...$panel->serving->middleware]);
    }

    public function register(PanelDefinition $panel): void
    {
        // Where a tenant has its own host, that one answers the panel's files too.
        $host = $panel->tenancy->domain === null ? $panel->serving->domain : null;
        if ($panel->programs->api !== null) {
            $this->on($panel->tenantHost(), fn () => $this->api->register($panel));
        }
        if ($panel->programs->mcp !== null) {
            $this->mcp->register($panel);
        }
        if ($panel->programs->oauth !== null) {
            $this->on($panel->host(), fn () => $this->oauth->register($panel));
        }
        if ($panel->hasReadinessRoute) {
            $this->on($host, fn (Router $router) => $router->get("{$panel->path}/ready", ReadinessController::class)->defaults('panel', $panel->id)->name("halogen.{$panel->id}.ready"));
        }
        if ($panel->renderer === null) {
            return;
        }
        // Outside the session, which neither the bundle nor the messages read.
        $this->router->get("vendor/halogen-{$panel->renderer->id}/{file}", BundleController::class)
            ->where('file', '.*')
            ->defaults('renderer', $panel->renderer->id);
        foreach (array_keys($panel->packages()) as $namespace) {
            $this->router->get("vendor/{$namespace}/{file}", PackageFileController::class)->where('file', '.*')->defaults('panel', $panel->id)->defaults('namespace', $namespace);
        }
        if ($panel->look->theme !== null) {
            $this->router->get($panel->look->theme, ThemeController::class)->defaults('panel', $panel->id);
        }
        $this->on($host, function (Router $router) use ($panel): void {
            $router->get("{$panel->path}/lang/{file}", CatalogController::class)->defaults('panel', $panel->id)->name("halogen.{$panel->id}.lang");
            if ($panel->security->contentSecurityPolicy->reportsToPanel()) {
                $router->post("{$panel->path}/csp-reports", CspReportController::class)->defaults('panel', $panel->id)->name("halogen.{$panel->id}.csp-reports")
                    ->middleware(ThrottleRequests::using(CspReportController::LIMITER));
            }
            if ($panel->look->hasManifest) {
                // A browser asks for it without the user's cookies.
                $router->get("{$panel->path}/manifest.webmanifest", ManifestController::class)->defaults('panel', $panel->id)->name("halogen.{$panel->id}.manifest");
            }
            // Its URL is the permission, which the browser's viewers send without the page's headers.
            $router->get("{$panel->path}/uploads/{as}", FileController::class)->whereIn('as', ['file', 'pdf', 'download'])->name("halogen.{$panel->id}.uploads.show");
        });

        $passkeys = rtrim(self::PASSKEY_ENDPOINTS.".{$panel->host()}", '.');
        if ($panel->accounts->hasPasskeyLogin && ! $this->router->has($passkeys)) {
            // A host has one, which its first panel with a passkey login answers.
            $this->on($panel->host(), fn (Router $router) => $router->get('.well-known/passkey-endpoints', [PasskeyLoginController::class, 'endpoints'])->defaults('panel', $panel->id)->name($passkeys)
                ->middleware(ThrottleRequests::with(PasskeyLoginController::OPTIONS_PER_MINUTE, prefix: 'halogen.passkey-endpoints')));
        }
        $this->on($panel->host(), fn (Router $router) => $router->prefix($panel->path)->name("halogen.{$panel->id}.")->middleware("halogen.{$panel->id}")
            ->group(function (Router $router) use ($panel): void {
                $router->withoutMiddleware(KeepPageOfEndedSession::class)->group(function (Router $router) use ($panel): void {
                    $router->middleware(RedirectMember::class)->group(function (Router $router) use ($panel): void {
                        $this->guests($router, $panel);
                    });
                    $this->added($router, $panel->extensions->routes);
                    $this->visitors($router, $panel);
                    if ($panel->accounts->impersonates) {
                        // Before what the panel asks of the user, whom it may refuse meanwhile.
                        $router->delete('impersonation', [ImpersonationController::class, 'destroy'])->name('impersonation.destroy');
                    }
                    if ($panel->accounts->verifiesEmailChanges) {
                        // The old address's link, whose reader may have lost their account.
                        $router->get('email-change/revert', [EmailChangeController::class, 'revert'])->name('email-change.revert');
                    }
                    if ($panel->accounts->multiFactor !== null) {
                        $router->prefix('multi-factor-authentication/challenge')->name('multi-factor-authentication.challenge')->controller(MultiFactorChallengeController::class)->group(function (Router $router): void {
                            $router->get('', 'show');
                            $router->post('', 'store')->name('.store');
                            $router->post('codes', 'resend')->name('.codes');
                        });
                    }
                    if ($panel->tenant !== null) {
                        // The renderer sends these under the page's path. A user who left the tenant still may log out.
                        self::underTenant($router, $panel)->name('tenant.')->group(fn (Router $router) => $this->visitors($router, $panel));
                    }
                });
                $admitted = [AdmitMember::class.':'.($panel->accounts->login === null ? 'login' : "halogen.{$panel->id}.login"), ...$panel->serving->authMiddleware];
                $router->middleware($admitted)->group(function (Router $router) use ($panel): void {
                    if (! $panel->accounts->verifiesEmail) {
                        $this->members($router, $panel);

                        return;
                    }
                    $router->get('verify-email', [EmailVerificationController::class, 'show'])->name('verify-email');
                    $router->post('verify-email', [EmailVerificationController::class, 'store'])->name('verify-email.store');
                    $router->get('verify-email/verify', [EmailVerificationController::class, 'verify'])->name('verify-email.verify');
                    $router->middleware(RequireVerifiedEmail::class)->group(fn (Router $router) => $this->members($router, $panel));
                });
            }));
    }

    /** @param Closure(Router): mixed $routes */
    private function on(?string $host, Closure $routes): void
    {
        $host === null ? $routes($this->router) : $this->router->domain($host)->group($routes);
    }

    private static function underTenant(Router $router, PanelDefinition $panel): RouteRegistrar
    {
        return $panel->tenancy->domain !== null ? $router->domain($panel->tenancy->domain) : $router->prefix(ltrim($panel->tenancy->path('{tenant}'), '/'));
    }

    /** What a guest sends too. */
    private function visitors(Router $router, PanelDefinition $panel): void
    {
        $router->post('logout', LogoutController::class)->name('logout');
        if (count($panel->languages->offered) > 1) {
            $router->put('locale', LocaleController::class)->name('locale');
        }
    }

    private function guests(Router $router, PanelDefinition $panel): void
    {
        if ($panel->accounts->login !== null) {
            $router->get('login', [LoginController::class, 'show'])->name('login');
            $router->post('login', [LoginController::class, 'store'])->name('login.store');
            if ($panel->accounts->socialProviders !== []) {
                $router->get('auth/{provider}/redirect', [SocialLoginController::class, 'create'])->name('social-login');
                $router->get('auth/{provider}/callback', [SocialLoginController::class, 'store'])->name('social-login.store');
            }
            if ($panel->accounts->hasPasskeyLogin) {
                $router->get('login/passkey', [PasskeyLoginController::class, 'create'])->name('login.passkey')
                    ->middleware(ThrottleRequests::with(PasskeyLoginController::OPTIONS_PER_MINUTE, prefix: "halogen.{$panel->id}.passkey"));
                $router->post('login/passkey', [PasskeyLoginController::class, 'store'])->name('login.passkey.store');
            }
        }
        if ($panel->accounts->resetsPasswords()) {
            $router->get('forgot-password', [PasswordResetController::class, 'create'])->name('forgot-password');
            $router->post('forgot-password', [PasswordResetController::class, 'store'])->name('forgot-password.store');
            $router->get('reset-password/{token}', [PasswordResetController::class, 'edit'])->name('reset-password');
            $router->post('reset-password', [PasswordResetController::class, 'update'])->name('reset-password.update');
        }
        if ($panel->accounts->registration !== null) {
            $router->get('register', [RegistrationController::class, 'create'])->name('register');
            $router->post('register', [RegistrationController::class, 'store'])->name('register.store');
        }
    }

    private function members(Router $router, PanelDefinition $panel): void
    {
        if ($panel->accounts->multiFactor === null) {
            $this->confirmation($router, $panel);
            $this->inside($router, $panel);

            return;
        }
        $router->middleware(RequireSecondFactor::class)->group(function (Router $router) use ($panel): void {
            $this->confirmation($router, $panel);
            $router->get('multi-factor-authentication/set-up', [MultiFactorAuthenticationController::class, 'show'])->name('multi-factor-authentication.set-up');
            $this->factors($router, $panel);
            if ($panel->tenant !== null) {
                // The profile posts under its page's path, which is the tenant's.
                self::underTenant($router, $panel)->name('tenant.')->middleware(IdentifyTenant::class)->group(fn (Router $router) => $this->factors($router, $panel));
            }
            $router->middleware(RequireSecondFactorSetUp::class)->group(fn (Router $router) => $this->inside($router, $panel));
        });
    }

    private function confirmation(Router $router, PanelDefinition $panel): void
    {
        $routes = function (Router $router) use ($panel): void {
            $router->get('confirm-password', [ConfirmPasswordController::class, 'show'])->name('confirm-password');
            $router->post('confirm-password', [ConfirmPasswordController::class, 'store'])->name('confirm-password.store');
            $router->get('confirm-password/status', PasswordConfirmationStatusController::class)->name('confirm-password.status');
            if ($panel->accounts->multiFactor !== null) {
                $router->post('confirm-password/codes', [ConfirmPasswordController::class, 'resend'])->name('confirm-password.codes');
            }
        };
        $routes($router);
        if ($panel->tenancy->domain !== null) {
            self::underTenant($router, $panel)->name('tenant.')->middleware(IdentifyTenant::class)->group($routes);
        }
    }

    /** What changes a user's second factors, once they confirmed that it's them. */
    private function factors(Router $router, PanelDefinition $panel): void
    {
        $settings = $panel->accounts->multiFactor;
        $router->prefix('multi-factor-authentication')->name('multi-factor-authentication.')->middleware(ConfirmBeforeFactorChange::class)
            ->controller(MultiFactorAuthenticationController::class)->group(function (Router $router) use ($settings): void {
                if ($settings?->app !== null) {
                    $router->get('app/create', 'createApp')->name('app.create');
                    $router->post('app', 'storeApp')->name('app.store');
                    $router->delete('app', 'destroyApp')->name('app.destroy');
                    $router->post('app/recovery-codes', 'storeRecoveryCodes')->name('app.recovery-codes');
                }
                if ($settings?->email !== null) {
                    $router->post('email/codes', 'sendEmailCode')->name('email.codes');
                    $router->post('email', 'storeEmail')->name('email.store');
                    $router->delete('email', 'destroyEmail')->name('email.destroy');
                }
                if ($settings?->hasPasskeys) {
                    $router->get('passkeys/create', 'createPasskey')->name('passkeys.create');
                    $router->post('passkeys', 'storePasskey')->name('passkeys.store');
                    $router->delete('passkeys/{passkey}', 'destroyPasskey')->name('passkeys.destroy');
                }
            });
        foreach ($this->actionsOf($panel) as $class => $resource) {
            if (is_a($class, MultiFactorAuthenticationProvider::class, true)) {
                $this->page($router, $class, $resource, $panel);
            }
        }
    }

    /** @return array<class-string, PageResource> */
    private function actionsOf(PanelDefinition $panel): array
    {
        return array_filter(PanelResources::build($panel, $this->container), fn (Resource $resource): bool => $resource instanceof PageResource);
    }

    private function inside(Router $router, PanelDefinition $panel): void
    {
        $this->added($router, $panel->extensions->authenticatedRoutes);
        $this->idle($router, $panel);
        if ($panel->programs->oauth !== null) {
            $router->middleware([RefuseOtherHosts::class, RefuseImpersonator::class])->group(function (Router $router): void {
                $router->get('oauth/authorize', [ConsentController::class, 'show'])->name('oauth.authorize');
                $router->post('oauth/authorize', [ConsentController::class, 'store'])->name('oauth.authorize.store');
            });
        }
        if ($panel->accounts->verifiesEmailChanges) {
            $router->get('email-change/verify', [EmailChangeController::class, 'verify'])->name('email-change.verify');
        }
        if ($panel->accounts->impersonates) {
            $router->get('impersonation/{user}', [ImpersonationController::class, 'store'])->name('impersonation.store');
        }
        if ($panel->tenant === null) {
            $this->pages($router, $panel);

            return;
        }
        $router->get('/', HomeController::class)->name('home');
        if ($panel->isBroadcasting) {
            // It answers for the user's own channel, and refuses a tenant's.
            $router->post('broadcasting/auth', BroadcastingController::class)->name('user.broadcasting.auth');
        }
        $registration = $panel->tenancy->registration;
        if ($registration !== null) {
            $this->uploads($router, $panel, 'registration.uploads');
            /** @var PanelPage $page */
            $page = $this->container->make($registration);
            $this->page($router, $registration, new PageResource($page), $panel);
        }
        $gate = $panel->tenancy->billing === null ? [] : [RequireTenantSubscription::class];
        self::underTenant($router, $panel)->middleware([IdentifyTenant::class, ...$panel->tenancy->middleware, ...$gate])->group(function (Router $router) use ($panel): void {
            if ($panel->tenancy->billing !== null) {
                $router->get($panel->tenancy->billingSlug, TenantBillingController::class)->name('billing')->withoutMiddleware(RequireTenantSubscription::class);
            }
            $this->pages($router, $panel);
        });
    }

    // Outside the tenant's own gate, whose page a member stays on too.
    private function idle(Router $router, PanelDefinition $panel): void
    {
        $routes = function (Router $router): void {
            $router->get('idle', [IdleController::class, 'show'])->name('idle');
            $router->post('idle', [IdleController::class, 'store'])->name('idle.store');
        };
        $panel->tenant === null ? $routes($router) : self::underTenant($router, $panel)->middleware(IdentifyTenant::class)->group($routes);
    }

    /** @param list<Closure(Router): mixed> $routes */
    private function added(Router $router, array $routes): void
    {
        foreach ($routes as $register) {
            $router->group([], $register);
        }
    }

    private function pages(Router $router, PanelDefinition $panel): void
    {
        if ($panel->accounts->profile !== null) {
            $router->put('password', [ProfileController::class, 'updatePassword'])->name('password.update')->withoutMiddleware(RequireTenantSubscription::class);
            if ($panel->accounts->hasDevices) {
                $router->delete('devices', [ProfileController::class, 'logOutOtherDevices'])->name('devices.destroy')->withoutMiddleware(RequireTenantSubscription::class);
            }
        }
        if ($panel->programs->hasTokens) {
            $router->post('access-tokens', [AccessTokenController::class, 'store'])->name('access-tokens.store')->withoutMiddleware(RequireTenantSubscription::class);
            $router->delete('access-tokens/{token}', [AccessTokenController::class, 'destroy'])->name('access-tokens.destroy')->withoutMiddleware(RequireTenantSubscription::class);
        }
        if ($panel->programs->oauth !== null) {
            $router->delete('ai-clients/{client}', [AiClientController::class, 'destroy'])->name('ai-clients.destroy')->withoutMiddleware(RequireTenantSubscription::class);
        }
        $this->uploads($router, $panel, 'uploads');
        $resources = PanelResources::build($panel, $this->container);
        if (! array_any($resources, fn (Resource $resource): bool => $resource->path() === '')) {
            $router->get('/', DashboardController::class)->name('dashboard');
        }
        // A tenant that hasn't paid still has its profile, its user's and the menus.
        $open = array_filter([$panel->accounts->profile, $panel->tenancy->profile, PanelActionsPage::class, TenantMenuPage::class]);
        // Laravel takes the first route that matches, so a page with a fixed segment goes before one with a value there.
        uasort($resources, fn (Resource $one, Resource $other): int => self::order($one) <=> self::order($other));
        foreach ($resources as $class => $resource) {
            if (is_a($class, MultiFactorAuthenticationProvider::class, true)) {
                continue;
            }
            match (true) {
                ! $resource->hasPages() => null,
                $class === $panel->tenancy->registration => null,
                in_array($class, $open, true) && $resource instanceof PageResource => $router->withoutMiddleware(RequireTenantSubscription::class)->group(fn (Router $router) => $this->page($router, $class, $resource, $panel)),
                $resource instanceof PageResource => $this->page($router, $class, $resource, $panel),
                $resource->lens() !== null => $this->lens($router, $class, $resource, $resource->lens(), $panel->savesViews),
                default => $this->resource($router, $class, $resource, $panel),
            };
        }
        foreach (array_unique(array_filter(array_map(fn (Resource $resource): ?string => $resource->cluster(), $resources))) as $cluster) {
            $slug = Cluster::of($cluster)->slug();
            $router->get($slug, ClusterController::class)->name($slug)->defaults('cluster', $cluster);
        }
        if (! $panel->globalSearch->isDisabled) {
            $router->get('global-search', GlobalSearchController::class)->name('global-search')
                ->middleware(ThrottleRequests::with(GlobalSearchController::PER_MINUTE, prefix: "halogen.{$panel->id}.global-search"));
        }
        if ($panel->savesViews) {
            $router->get('saved-views', SavedViewLinkController::class)->name('saved-views');
        }
        if ($panel->activityLog?->ability !== null) {
            $router->get('activity', ActivityController::class)->name('activity.index');
        }
        if ($panel->activityLog?->exportAbility !== null) {
            $router->post('activity/exports', [ActivityExportController::class, 'store'])->name('activity.exports.store');
            $router->get('activity/exports/stream', [ActivityExportController::class, 'stream'])->name('activity.exports.stream');
        }
        if ($panel->assistant !== null) {
            $this->assistant($router);
        }
        if ($panel->keepsScreens) {
            $this->screens($router);
        }
        if ($panel->isBroadcasting) {
            $router->post('broadcasting/auth', BroadcastingController::class)->name('broadcasting.auth');
        }
        if ($panel->notifications->isStored) {
            $router->post('queued-runs/files', [ActionFileController::class, 'store'])->name('queued-runs.files');
            $router->withoutMiddleware(RequireTenantSubscription::class)->group(function (Router $router): void {
                $router->patch('database-notifications', [DatabaseNotificationController::class, 'readAll'])->name('database-notifications.read-all');
                $router->delete('database-notifications', [DatabaseNotificationController::class, 'clear'])->name('database-notifications.clear');
                $router->patch('database-notifications/{notification}', [DatabaseNotificationController::class, 'update'])->name('database-notifications.update');
                $router->delete('database-notifications/{notification}', [DatabaseNotificationController::class, 'destroy'])->name('database-notifications.destroy');
                // A queued run tells how it ended under the bell, so a panel without one has none.
                $router->delete('queued-runs/{run}', [QueuedRunController::class, 'destroy'])->name('queued-runs.destroy');
            });
        }
        // A page that the panel lacks is a 404 in its own shell.
        $router->fallback(fn () => abort(404))->name('missing');
    }

    private function assistant(Router $router): void
    {
        $router->prefix('assistant/conversations')->name('assistant.')->where(['conversation' => self::ULID, 'call' => 'call-[0-9]{1,9}-[0-9]{1,4}'])->group(function (Router $router): void {
            $router->get('', [ConversationController::class, 'index'])->name('conversations.index');
            $router->post('', [AnswerController::class, 'store'])->name('conversations.store');
            $router->get('{conversation}', [ConversationController::class, 'show'])->name('conversations.show');
            $router->patch('{conversation}', [ConversationController::class, 'update'])->name('conversations.update');
            $router->delete('{conversation}', [ConversationController::class, 'destroy'])->name('conversations.destroy');
            $router->post('{conversation}/messages', [AnswerController::class, 'store'])->name('messages.store');
            $router->post('{conversation}/approvals', [AnswerController::class, 'approve'])->name('approvals.store');
            $router->get('{conversation}/run', [AnswerController::class, 'show'])->name('run.show');
            $router->delete('{conversation}/run', [AnswerController::class, 'destroy'])->name('run.destroy');
            $router->get('{conversation}/calls/{call}', [ConversationController::class, 'call'])->name('calls.show');
            $router->get('{conversation}/calls/{call}/screen', [CalledScreenController::class, 'show'])->name('calls.screen');
            $router->get('{conversation}/calls/{call}/screen/{part}', [CalledScreenController::class, 'part'])->whereNumber('part')->name('calls.screen.part');
        });
    }

    private function screens(Router $router): void
    {
        $router->prefix('screens')->name('screens.')->where(['screen' => self::ULID])->group(function (Router $router): void {
            $router->get('', [ScreenController::class, 'index'])->name('index');
            $router->post('', [ScreenController::class, 'store'])->name('store');
            $router->get('{screen}', [ScreenController::class, 'show'])->name('show');
            $router->patch('{screen}', [ScreenController::class, 'update'])->name('update');
            $router->delete('{screen}', [ScreenController::class, 'destroy'])->name('destroy');
            $router->get('{screen}/{part}', [ScreenController::class, 'part'])->whereNumber('part')->name('part');
        });
    }

    private function uploads(Router $router, PanelDefinition $panel, string $name): void
    {
        $router->post('uploads', UploadController::class)->name("{$name}.store")
            ->middleware(ThrottleRequests::with(UploadController::PER_MINUTE, prefix: "halogen.{$panel->id}.uploads"));
    }

    /**
     * @param  class-string  $class
     * @param  \Halogen\Resource<Model>  $resource
     */
    private function resource(Router $router, string $class, Resource $resource, PanelDefinition $panel): void
    {
        $parent = $resource->parentResource();
        if ($parent === null) {
            $this->records($router, $class, $resource, $resource->path(), $panel);
            if (MemberRecord::isOf($resource, $panel)) {
                self::name([
                    ...($panel->programs->hasTokens ? ['access-tokens.destroy' => $router->delete("{$resource->path()}/{record}/access-tokens/{token}", [AccessTokenController::class, 'destroyOf'])] : []),
                    ...($panel->programs->oauth === null ? [] : ['ai-clients.destroy' => $router->delete("{$resource->path()}/{record}/ai-clients/{client}", [AiClientController::class, 'destroyOf'])]),
                ], $class, $resource);
            }

            return;
        }
        $router->middleware(BindParent::class)->group(fn (Router $router) => $this->records($router, $class, $resource, self::address($resource), $panel));
    }

    /**
     * Where the resource or the page is, with the keys of what it is under.
     *
     * @param  \Halogen\Resource<Model>  $resource
     */
    private static function address(Resource $resource, string $key = 'parent'): string
    {
        $parent = $resource->parentResource();

        return $parent === null ? $resource->path() : self::address($parent, 'grandparent')."/{{$key}}/{$resource->slug()}";
    }

    /**
     * What a lens's list asks for. Its records' pages and actions are the resource's.
     *
     * @param  class-string  $class
     * @param  \Halogen\Resource<Model>  $resource
     */
    private function lens(Router $router, string $class, Resource $resource, Lens $lens, bool $savesViews): void
    {
        $slug = PanelResources::listPath($resource);
        $throttle = ThrottleRequests::using(LiveRequests::LIMITER);
        $routes = [
            ...$this->rows($router, $slug, $savesViews),
            'bulk-action' => $router->post("{$slug}/bulk-actions/{action}", BulkActionController::class)->middleware([$throttle, HandlePrecognitiveRequests::class]),
            'bulk-action.form-state' => $router->post("{$slug}/bulk-actions/{action}/form-state", [ActionController::class, 'bulkFormState'])->middleware($throttle),
            'bulk-action-options' => $router->get("{$slug}/bulk-actions/{action}/fields/{field}/options", [ActionController::class, 'bulkOptions']),
            'bulk-action-download' => $router->get("{$slug}/bulk-actions/downloads/{token}", [BulkActionController::class, 'download']),
            ...self::optionForms($router, 'bulk-action-', "{$slug}/bulk-actions/{action}/", ['runsOnSelection' => true]),
            'filter-options' => $router->get("{$slug}/filters/{filter}/options", [OptionsController::class, 'filter']),
            'filter-field-options' => $router->get("{$slug}/filters/{filter}/fields/{field}/options", [OptionsController::class, 'filterField']),
            // An import writes the resource's records, whichever list it opens from.
            ...self::exports($router, "{$slug}/"),
        ];
        self::name(array_combine(array_map(fn (string $verb): string => "lenses.{$lens->name}.{$verb}", array_keys($routes)), $routes), $class, $resource);
    }

    /**
     * The list and what it asks for of its rows, which a lens has at its own path.
     *
     * @return array<string, Route>
     */
    private function rows(Router $router, string $slug, bool $savesViews): array
    {
        return [
            'index' => $router->get($slug, [ResourceController::class, 'index']),
            'expansion' => $router->get("{$slug}/{record}/expansion", [ListController::class, 'expansion']),
            'column-options' => $router->get("{$slug}/columns/{column}/options", [ListController::class, 'columnOptions']),
            'update-column' => $router->patch("{$slug}/{record}/columns/{column}", [ListController::class, 'updateColumn']),
            ...($savesViews ? [
                'saved-views.store' => $router->post("{$slug}/saved-views", [SavedViewController::class, 'store']),
                'saved-views.update' => $router->patch("{$slug}/saved-views/{view}", [SavedViewController::class, 'update']),
                'saved-views.destroy' => $router->delete("{$slug}/saved-views/{view}", [SavedViewController::class, 'destroy']),
            ] : []),
        ];
    }

    /**
     * @param  class-string  $class
     * @param  \Halogen\Resource<Model>  $resource
     */
    private function records(Router $router, string $class, Resource $resource, string $slug, PanelDefinition $panel): void
    {
        $throttle = ThrottleRequests::using(LiveRequests::LIMITER);
        $live = [$throttle, HandlePrecognitiveRequests::class];
        $routes = [
            ...$this->rows($router, $slug, $panel->savesViews),
            ...($resource->isSimple() ? [] : [
                'create' => $router->get("{$slug}/create", [ResourceController::class, 'create']),
                'edit' => $router->get("{$slug}/{record}/edit", [ResourceController::class, 'edit']),
            ]),
            'show' => $router->get("{$slug}/{record}", [ResourceController::class, 'show']),
            'record-view' => $router->get("{$slug}/{record}/record-view", [ResourceController::class, 'recordView']),
            'peek' => $router->get("{$slug}/{record}/peek", PeekController::class),
            'reorderings' => $router->post("{$slug}/reorderings", [ListController::class, 'reorder']),
            'store' => $router->post($slug, [ResourceController::class, 'store'])->middleware($live),
            'update' => $router->patch("{$slug}/{record}", [ResourceController::class, 'update'])->middleware($live),
            'form-state' => $router->post("{$slug}/form-state", [FormStateController::class, 'change'])->middleware($throttle),
            'form-action' => $router->post("{$slug}/form-actions/{action}", [FormStateController::class, 'run']),
            'bulk-action' => $router->post("{$slug}/bulk-actions/{action}", BulkActionController::class)->middleware($live),
            'bulk-action.form-state' => $router->post("{$slug}/bulk-actions/{action}/form-state", [ActionController::class, 'bulkFormState'])->middleware($throttle),
            'field-options' => $router->get("{$slug}/fields/{field}/options", [OptionsController::class, 'field']),
            ...self::optionForms($router, '', "{$slug}/"),
            ...self::optionForms($router, 'record-action-', "{$slug}/{record}/actions/{action}/"),
            ...self::optionForms($router, 'resource-action-', "{$slug}/actions/{action}/"),
            ...self::optionForms($router, 'bulk-action-', "{$slug}/bulk-actions/{action}/", ['runsOnSelection' => true]),
            'field-table' => $router->get("{$slug}/fields/{field}/table", SelectTableController::class),
            'field-mentions' => $router->get("{$slug}/fields/{field}/mentions", [EditorController::class, 'mentions']),
            'block-form' => $router->get("{$slug}/fields/{field}/blocks/{block}", [EditorController::class, 'form']),
            'block-form.store' => $router->post("{$slug}/fields/{field}/blocks/{block}", [EditorController::class, 'preview']),
            'block-preview' => $router->post("{$slug}/fields/{field}/blocks/{block}/preview", [EditorController::class, 'storedPreview']),
            'filter-options' => $router->get("{$slug}/filters/{filter}/options", [OptionsController::class, 'filter']),
            'filter-field-options' => $router->get("{$slug}/filters/{filter}/fields/{field}/options", [OptionsController::class, 'filterField']),
            'undo' => $router->post("{$slug}/undo/{token}", [UndoController::class, 'store']),
            'undo.forget' => $router->delete("{$slug}/undo/{token}", [UndoController::class, 'destroy']),
            'record-action' => $router->post("{$slug}/{record}/actions/{action}", [ActionController::class, 'record'])->middleware($live),
            'record-action.form-state' => $router->post("{$slug}/{record}/actions/{action}/form-state", [ActionController::class, 'formState'])->middleware($throttle),
            'action-modal' => $router->get("{$slug}/{record}/action-modal", [ActionController::class, 'modal']),
            'action-download' => $router->get("{$slug}/{record}/action-downloads/{token}", [ActionController::class, 'download']),
            'record-action-options' => $router->get("{$slug}/{record}/actions/{action}/fields/{field}/options", [ActionController::class, 'options']),
            'resource-action' => $router->post("{$slug}/actions/{action}", [ActionController::class, 'resource'])->middleware($live),
            'resource-action.form-state' => $router->post("{$slug}/actions/{action}/form-state", [ActionController::class, 'formState'])->middleware($throttle),
            'resource-action-options' => $router->get("{$slug}/actions/{action}/fields/{field}/options", [ActionController::class, 'options']),
            'resource-action-download' => $router->get("{$slug}/actions/downloads/{token}", [ActionController::class, 'resourceDownload']),
            'bulk-action-options' => $router->get("{$slug}/bulk-actions/{action}/fields/{field}/options", [ActionController::class, 'bulkOptions']),
            'bulk-action-download' => $router->get("{$slug}/bulk-actions/downloads/{token}", [BulkActionController::class, 'download']),
        ];
        if (DiscussionAccess::has($panel, $resource)) {
            $routes += self::discussion($router, "{$slug}/{record}");
        }
        // A form is built when a route reaches it, and never here: the boot of a worker would keep what it reads for the first request.
        if ($panel->collaboration->keepsDrafts) {
            $routes['collaboration'] = $router->get("{$slug}/{record}/fields/{field}/collaboration", [CollaborationController::class, 'show']);
            $routes['collaboration.store'] = $router->post("{$slug}/{record}/fields/{field}/collaboration", [CollaborationController::class, 'store']);
        }
        if ($panel->activityLog !== null && $resource->hasActivityLog() && $resource->isRestorable()) {
            $restore = "{$slug}/{record}/activity/{entry}/restore";
            $routes['activity.restore.show'] = $router->get($restore, [ActivityRestoreController::class, 'show']);
            $routes['activity.restore'] = $router->post($restore, [ActivityRestoreController::class, 'store']);
        }
        foreach ($this->managers->pages($resource) as $manager) {
            $routes["relation.{$manager->slug()}"] = $router->get("{$slug}/{record}/{$manager->slug()}", RelationPageController::class)->defaults('relation', $manager->name);
        }
        self::name([...$routes, ...self::transfers($router, "{$slug}/")], $class, $resource);
        if ($this->managers->of($resource) !== []) {
            $router->prefix("{$slug}/{owner}/relations/{relation}")->name(PanelResources::routeName($resource).'.relations.')->middleware(BindRelationManager::class)
                ->group(fn (Router $router) => $this->relations($router, $class));
        }
    }

    /** @param class-string $class */
    private function page(Router $router, string $class, PageResource $resource, PanelDefinition $panel): void
    {
        $parent = $resource->parentResource();
        if ($parent === null) {
            $this->own($router, $class, $resource, $resource->path(), $panel);

            return;
        }
        $router->middleware(BindParent::class)->group(fn (Router $router) => $this->own($router, $class, $resource, self::address($resource), $panel));
    }

    /**
     * @param  \Halogen\Resource<Model>  $resource
     * @return list<bool>
     */
    private static function order(Resource $resource): array
    {
        return $resource instanceof PageResource ? $resource->address()->order() : [];
    }

    /** @param class-string $class */
    private function own(Router $router, string $class, PageResource $resource, string $slug, PanelDefinition $panel): void
    {
        $page = $resource->page;
        $throttle = ThrottleRequests::using(LiveRequests::LIMITER);
        $live = [$throttle, HandlePrecognitiveRequests::class];
        $runs = ! $page instanceof OfRecord;
        $routes = $runs ? [
            'resource-action' => $router->post("{$slug}/actions/{action}", [ActionController::class, 'resource'])->middleware([...$live, ...(is_a($class, MultiFactorAuthenticationProvider::class, true) ? [ConfirmBeforeFactorChange::class] : [])]),
            'resource-action.form-state' => $router->post("{$slug}/actions/{action}/form-state", [ActionController::class, 'formState'])->middleware($throttle),
            'resource-action-options' => $router->get("{$slug}/actions/{action}/fields/{field}/options", [ActionController::class, 'options']),
            ...($page instanceof PanelActionsPage ? [] : ['resource-action-download' => $router->get("{$slug}/actions/downloads/{token}", [ActionController::class, 'resourceDownload'])]),
        ] : [];
        if ($page instanceof Page) {
            $routes['index'] = $router->get($slug, [PageController::class, 'show']);
        }
        if ($page instanceof OfRecord && ! $page instanceof FormPage) {
            $routes['read-only'] = $router->patch($slug, fn () => abort(404));
        }
        if ($page instanceof FormPage) {
            $routes += [
                'update' => $router->patch($slug, [PageController::class, 'update'])->middleware($live),
                ...($runs ? [
                    'form-state' => $router->post("{$slug}/form-state", [FormStateController::class, 'change'])->middleware($throttle),
                    'form-action' => $router->post("{$slug}/form-actions/{action}", [FormStateController::class, 'run']),
                ] : []),
                'field-options' => $router->get("{$slug}/fields/{field}/options", [OptionsController::class, 'field']),
                'field-mentions' => $router->get("{$slug}/fields/{field}/mentions", [EditorController::class, 'mentions']),
                'block-form' => $router->get("{$slug}/fields/{field}/blocks/{block}", [EditorController::class, 'form']),
                'block-form.store' => $router->post("{$slug}/fields/{field}/blocks/{block}", [EditorController::class, 'preview']),
                'block-preview' => $router->post("{$slug}/fields/{field}/blocks/{block}/preview", [EditorController::class, 'storedPreview']),
            ];
        }
        if (DiscussionAccess::has($panel, $resource)) {
            $routes += self::discussion($router, $slug);
        }
        if ($class === $panel->accounts->profile && $panel->collaboration->switchesMail()) {
            $routes['discussion-mail'] = $router->put("{$slug}/discussion-mail", [ProfileController::class, 'updateDiscussionMail']);
        }
        if ($class === $panel->accounts->profile && $panel->accounts->deletesAccounts) {
            $routes['destroy'] = $router->delete($slug, [ProfileController::class, 'destroy']);
        }
        if ($page instanceof Dashboard) {
            $routes += [
                'index' => $router->get($slug, [PageController::class, 'dashboard']),
                'field-options' => $router->get("{$slug}/fields/{field}/options", [OptionsController::class, 'field']),
                ...(DashboardLayouts::has($panel, $page) ? [
                    'layout.update' => $router->put("{$slug}/layout", [DashboardLayoutController::class, 'update']),
                    'layout.destroy' => $router->delete("{$slug}/layout", [DashboardLayoutController::class, 'destroy']),
                ] : []),
            ];
        }
        if ($page instanceof CustomPage) {
            $routes['index'] = $router->get($slug, [PageController::class, 'custom']);
            foreach ($page->handlers() as $name => $handler) {
                $routes["handler.{$name}"] = $router->post("{$slug}/{$name}", $handler);
            }
        }
        foreach ($routes as $route) {
            $route->middleware(AuthorizePage::class.":{$class}")->where($page instanceof CustomPage ? $page->where() : []);
        }
        self::name($routes, $class, $resource);
    }

    /**
     * Those of a record's discussion, or of a page's.
     *
     * @return array<string, Route>
     */
    private static function discussion(Router $router, string $under): array
    {
        return [
            'discussion.index' => $router->get("{$under}/discussion", [DiscussionController::class, 'index']),
            'discussion.store' => $router->post("{$under}/discussion", [DiscussionController::class, 'store']),
            'discussion.mentions' => $router->get("{$under}/discussion/mentions", [DiscussionController::class, 'mentions']),
            'discussion.update' => $router->patch("{$under}/discussion/{message}", [DiscussionController::class, 'update']),
            'discussion.answer' => $router->post("{$under}/discussion/{message}/answer", [DiscussionController::class, 'answerAgain']),
            'discussion.destroy' => $router->delete("{$under}/discussion/{message}", [DiscussionController::class, 'destroy']),
            'discussion.mute' => $router->post("{$under}/discussion/{message}/mute", [DiscussionController::class, 'mute']),
            'discussion.unmute' => $router->delete("{$under}/discussion/{message}/mute", [DiscussionController::class, 'unmute']),
        ];
    }

    /**
     * Those of a list's export and import.
     *
     * @return array<string, Route>
     */
    private static function transfers(Router $router, string $list = ''): array
    {
        return [
            ...self::exports($router, $list),
            'imports.store' => $router->post("{$list}imports", [ImportController::class, 'store']),
            'imports.example' => $router->get("{$list}imports/example", [ImportController::class, 'example']),
            'imports.retry' => $router->post("{$list}imports/retry/{import}", [ImportController::class, 'retry']),
            'imports.failures' => $router->get("{$list}imports/{import}/failures", [ImportController::class, 'failures'])->where('import', self::ULID),
            ...self::dialog($router, $list, 'import'),
        ];
    }

    /** @return array<string, Route> */
    private static function exports(Router $router, string $list): array
    {
        return [
            'exports.store' => $router->post("{$list}exports", [ExportController::class, 'store']),
            'exports.stream' => $router->get("{$list}exports/streams/{token}", [ExportController::class, 'stream']),
            'exports.show' => $router->get("{$list}exports/{file}", [ExportController::class, 'show'])->where('file', self::ULID.'\.[a-z0-9]+'),
            ...self::dialog($router, $list, 'export'),
        ];
    }

    /**
     * The option forms of the selects of a form, which is the resource's own or that of an action's modal.
     *
     * @param  array<string, mixed>  $defaults
     * @return array<string, Route>
     */
    private static function optionForms(Router $router, string $verb, string $form, array $defaults = []): array
    {
        $path = "{$form}fields/{field}/option-form";
        $live = [ThrottleRequests::using(LiveRequests::LIMITER), HandlePrecognitiveRequests::class];
        $routes = [
            "{$verb}option-form" => $router->get($path, [OptionFormController::class, 'create']),
            "{$verb}option-form.store" => $router->post($path, [OptionFormController::class, 'store'])->middleware($live),
            "{$verb}option-form.edit" => $router->get("{$path}/{key}", [OptionFormController::class, 'edit']),
            "{$verb}option-form.update" => $router->patch("{$path}/{key}", [OptionFormController::class, 'update'])->middleware($live),
        ];
        foreach ($routes as $route) {
            $route->setDefaults($defaults);
        }

        return $routes;
    }

    /**
     * What the options of an export or an import ask for.
     *
     * @param  'export'|'import'  $transfer
     * @return array<string, Route>
     */
    private static function dialog(Router $router, string $list, string $transfer): array
    {
        return [
            "{$transfer}s.form-state" => $router->post("{$list}{$transfer}s/form-state", [TransferOptionsController::class, 'formState'])->middleware(ThrottleRequests::using(LiveRequests::LIMITER))->defaults('transfer', $transfer),
            "{$transfer}s.options" => $router->get("{$list}{$transfer}s/fields/{field}/options", [TransferOptionsController::class, 'options'])->defaults('transfer', $transfer),
        ];
    }

    /**
     * @param  array<string, Route>  $routes
     * @param  \Halogen\Resource<Model>  $resource
     */
    private static function name(array $routes, string $class, Resource $resource): void
    {
        foreach ($routes as $verb => $route) {
            // The home's own name is what a panel without one has too.
            $route->name(PanelResources::routeName($resource).($verb === 'index' && $resource->path() === '' ? '' : ".{$verb}"))->defaults('resource', $class);
        }
    }

    /**
     * Those of the related records, which `BindRelationManager` gives a resource of their own.
     *
     * @param  class-string  $class
     */
    private function relations(Router $router, string $class): void
    {
        $throttle = ThrottleRequests::using(LiveRequests::LIMITER);
        $live = [$throttle, HandlePrecognitiveRequests::class];
        $routes = [
            'store' => $router->post('/', [RelationManagerController::class, 'store'])->middleware($live),
            'form-state' => $router->post('form-state', [FormStateController::class, 'change'])->middleware($throttle),
            'field-options' => $router->get('fields/{field}/options', [OptionsController::class, 'field']),
            ...self::optionForms($router, '', ''),
            ...self::optionForms($router, 'bulk-action-', 'bulk-actions/{action}/', ['runsOnSelection' => true]),
            ...self::optionForms($router, 'resource-action-', 'actions/{action}/'),
            ...self::optionForms($router, 'record-action-', '{record}/actions/{action}/'),
            'field-table' => $router->get('fields/{field}/table', SelectTableController::class),
            'field-mentions' => $router->get('fields/{field}/mentions', [EditorController::class, 'mentions']),
            'block-form' => $router->get('fields/{field}/blocks/{block}', [EditorController::class, 'form']),
            'block-form.store' => $router->post('fields/{field}/blocks/{block}', [EditorController::class, 'preview']),
            'block-preview' => $router->post('fields/{field}/blocks/{block}/preview', [EditorController::class, 'storedPreview']),
            'filter-options' => $router->get('filters/{filter}/options', [OptionsController::class, 'filter']),
            'filter-field-options' => $router->get('filters/{filter}/fields/{field}/options', [OptionsController::class, 'filterField']),
            'bulk-action' => $router->post('bulk-actions/{action}', BulkActionController::class)->middleware($live),
            'bulk-action.form-state' => $router->post('bulk-actions/{action}/form-state', [ActionController::class, 'bulkFormState'])->middleware($throttle),
            'bulk-action-options' => $router->get('bulk-actions/{action}/fields/{field}/options', [ActionController::class, 'bulkOptions']),
            'resource-action' => $router->post('actions/{action}', [ActionController::class, 'resource'])->middleware($live),
            'resource-action.form-state' => $router->post('actions/{action}/form-state', [ActionController::class, 'formState'])->middleware($throttle),
            'resource-action-options' => $router->get('actions/{action}/fields/{field}/options', [ActionController::class, 'options']),
            'resource-action-table' => $router->get('actions/{action}/fields/{field}/table', [SelectTableController::class, 'action']),
            'edit' => $router->get('{record}', [RelationManagerController::class, 'edit']),
            'update' => $router->patch('{record}', [RelationManagerController::class, 'update'])->middleware($live),
            'action-modal' => $router->get('{record}/action-modal', [ActionController::class, 'modal']),
            'record-action' => $router->post('{record}/actions/{action}', [ActionController::class, 'record'])->middleware($live),
            'record-action.form-state' => $router->post('{record}/actions/{action}/form-state', [ActionController::class, 'formState'])->middleware($throttle),
            'record-action-options' => $router->get('{record}/actions/{action}/fields/{field}/options', [ActionController::class, 'options']),
        ];
        foreach ([...$routes, ...self::transfers($router)] as $verb => $route) {
            $route->name($verb)->defaults('resource', $class);
        }
    }
}
