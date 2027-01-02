<?php

declare(strict_types=1);

namespace Halogen;

use Closure;
use Halogen\Accounts\AccountSettings;
use Halogen\Accounts\Login;
use Halogen\Accounts\MultiFactorAuthentication;
use Halogen\Accounts\Registration;
use Halogen\Accounts\RequestPasswordReset;
use Halogen\Accounts\ResetPassword;
use Halogen\Accounts\SocialProvider;
use Halogen\Action\KeyBinding;
use Halogen\ActivityLog\ActivityLogEntry;
use Halogen\ActivityLog\ActivityLogSettings;
use Halogen\Ai\OAuthServer;
use Halogen\Ai\ProgramSettings;
use Halogen\Api\Api;
use Halogen\Appearance\Look;
use Halogen\Appearance\PageUrl;
use Halogen\Assistant\Assistant;
use Halogen\Authorization\PolicyAbility;
use Halogen\Collaboration\CollaborationSettings;
use Halogen\Discussions\DiscussionReason;
use Halogen\Discussions\DiscussionSettings;
use Halogen\Form\FormDefaults;
use Halogen\GlobalSearch\GlobalSearchProvider;
use Halogen\GlobalSearch\GlobalSearchSettings;
use Halogen\I18n\Catalogs;
use Halogen\I18n\LanguageSettings;
use Halogen\I18n\SetsLanguages;
use Halogen\I18n\Timezone;
use Halogen\Icons\IconSet;
use Halogen\Mcp\Mcp;
use Halogen\Navigation\MenuItem;
use Halogen\Navigation\Navigation;
use Halogen\Navigation\NavigationBuilder;
use Halogen\Navigation\NavigationGroup;
use Halogen\Navigation\NavigationItem;
use Halogen\Navigation\Sidebar;
use Halogen\Notifications\NotificationSettings;
use Halogen\Plugins\PanelPlugins;
use Halogen\Schema\CustomIcon;
use Halogen\Schema\DatabaseNotificationsPosition;
use Halogen\Schema\Density;
use Halogen\Schema\Icon;
use Halogen\Schema\IconAlias;
use Halogen\Schema\NotificationsPosition;
use Halogen\Schema\SubNavigationPosition;
use Halogen\Schema\ThemeMode;
use Halogen\Schema\UserMenuPosition;
use Halogen\Schema\Width;
use Halogen\Security\Directive;
use Halogen\Security\SecuritySettings;
use Halogen\Security\SessionLock;
use Halogen\Tenancy\SetsTenants;
use Halogen\Tenancy\TenantSettings;
use Halogen\Widgets\NoFilters;
use Halogen\Widgets\Placement;
use Halogen\Widgets\Widget;
use Illuminate\Contracts\Auth\Authenticatable;
use Illuminate\Http\Request;
use Illuminate\Routing\Router;
use InvalidArgumentException;
use LogicException;

final class Panel
{
    use SetsLanguages;
    use SetsServing;
    use SetsTenants;

    /** The version of the schema that this Halogen draws. */
    public const int SCHEMA = 1;

    private string $path;

    private ?string $brandName = null;

    private ?Renderer $renderer = null;

    private ?string $guard = null;

    private ?string $access = null;

    private int $loginRateLimit = 5;

    /** @var list<class-string<Resource<*>>> */
    private array $resources = [];

    /** @var list<class-string<PanelPage>> */
    private array $pages = [];

    /** @var list<class-string> Both of the above, in the order that the panel added them. */
    private array $members = [];

    /** @var list<string> */
    private array $discovers = [];

    /** @var list<NavigationGroup> */
    private array $navigationGroups = [];

    /** @var list<NavigationItem> */
    private array $navigationItems = [];

    private ?Closure $navigationUsing = null;

    /** @var list<list<MenuItem>> */
    private array $userMenu = [];

    private ?UserMenuPosition $userMenuPosition = null;

    private ?Sidebar $sidebar = null;

    /** @var list<AssetModule> */
    private array $assetModules = [];

    /** @var array<string, bool|string|Density|SubNavigationPosition|Width> */
    private array $shell = [];

    private readonly PanelExtensions $extensions;

    private ?string $filesDisk = null;

    private int $exportsRetention = 7;

    private ?FormDefaults $formDefaults = null;

    /** @var array{login?: class-string<Login>|null, loginField?: string, verifiesEmailChanges?: bool, impersonates?: bool, admitsGuests?: bool, socialProviders?: list<SocialProvider>, requestPasswordReset?: class-string<RequestPasswordReset>, resetPassword?: class-string<ResetPassword>, registration?: class-string<Registration<*>>, verifiesEmail?: bool, profile?: class-string<FormPage<*>>, hasDevices?: bool, confirmationSeconds?: int, deletesAccounts?: bool, deletionAbility?: string, onDeletion?: Closure, userName?: Closure, userAvatar?: Closure, multiFactor?: MultiFactorAuthentication, hasPasskeyLogin?: bool, timeboxMilliseconds?: int} */
    private array $accounts = [];

    /** @var list<class-string<Widget<NoFilters>>|Placement<NoFilters>> */
    private array $widgets = [];

    private bool $needsHome = false;

    private readonly NotificationSettings $notifications;

    private readonly CollaborationSettings $collaboration;

    private readonly SecuritySettings $security;

    private bool $savesViews = false;

    private bool $keepsDashboardLayouts = false;

    private readonly GlobalSearchSettings $globalSearch;

    private readonly PanelPlugins $plugins;

    private readonly Look $look;

    private bool $isBroadcasting = false;

    private bool $hasUi = true;

    private ?Api $api = null;

    private ?Mcp $mcp = null;

    private ?Assistant $assistant = null;

    private bool $keepsScreens = false;

    private ?OAuthServer $oauth = null;

    private bool $hasTokens = false;

    private int $maxTokenLifetime = ProgramSettings::LONGEST_LIFETIME;

    private bool $hasReadinessRoute = false;

    private RedirectPage $createPageRedirect = RedirectPage::Edit;

    private RedirectPage $editPageRedirect = RedirectPage::Edit;

    /** @var class-string<ActivityLogEntry>|null */
    private ?string $activityLog = null;

    private ?string $activityLogAbility = null;

    private ?string $activityLogExportAbility = null;

    private ?int $activityLogRetention = null;

    private ?int $maxPendingUploadBytes = null;

    private bool $rendersOnServer = false;

    private function __construct(public readonly string $id)
    {
        $this->path = $id;
        $this->extensions = new PanelExtensions;
        $this->notifications = new NotificationSettings;
        $this->globalSearch = new GlobalSearchSettings;
        $this->plugins = new PanelPlugins;
        $this->look = new Look;
        $this->serving = new Serving;
        $this->tenancy = new TenantSettings;
        $this->languages = new LanguageSettings;
        $this->collaboration = new CollaborationSettings;
        $this->security = new SecuritySettings;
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
        $this->plugins->hostSets(__FUNCTION__);
        $this->path = trim($path, '/');

        return $this;
    }

    /** The application's name, unless set. */
    public function brandName(string $name): self
    {
        $this->plugins->sets(__FUNCTION__);
        $this->brandName = $name;

        return $this;
    }

    /** @param string $url The logo in place of the panel's name, such as `/logo.svg`. */
    public function brandLogo(string $url): self
    {
        return $this->show(__FUNCTION__, PageUrl::check($url));
    }

    public function darkModeBrandLogo(string $url): self
    {
        return $this->show(__FUNCTION__, PageUrl::check($url));
    }

    /** @param string $height A CSS length, such as `2rem`. */
    public function brandLogoHeight(string $height): self
    {
        return trim($height) !== '' && strpbrk($height, ';{}<>') === false
            ? $this->show(__FUNCTION__, $height)
            : throw new InvalidArgumentException("The logo's height [{$height}] is no CSS length: give one such as `2rem`.");
    }

    /** @param string $url The logo of a collapsed sidebar, such as a square mark. */
    public function brandLogoCollapsed(string $url): self
    {
        return $this->show(__FUNCTION__, PageUrl::check($url));
    }

    /** @param string $url The icon of the browser's tab, such as `/favicon.svg`, in place of the brand name's initials. */
    public function favicon(string $url): self
    {
        $this->plugins->sets(__FUNCTION__);
        $this->look->favicon = PageUrl::check($url);

        return $this;
    }

    /** @param string $url The icon on a phone's home screen: a PNG, 180 pixels square. */
    public function touchIcon(string $url): self
    {
        $this->plugins->sets(__FUNCTION__);
        $this->look->touchIcon = PageUrl::check($url);

        return $this;
    }

    /** Lets a browser install the panel as an app, under its name, its touch icon and its theme color. */
    public function manifest(): self
    {
        $this->plugins->sets(__FUNCTION__);
        $this->look->hasManifest = true;

        return $this;
    }

    public function themeColor(ThemeColor $color): self
    {
        $this->plugins->sets(__FUNCTION__);
        $this->look->themeColor = $color;

        return $this;
    }

    public function colors(Colors $colors): self
    {
        $this->plugins->sets(__FUNCTION__);
        $this->look->colors = $colors;

        return $this;
    }

    public function font(Font $font): self
    {
        return $this->write(__FUNCTION__, 'sans', $font);
    }

    /** The font of code and slugs. */
    public function monoFont(Font $font): self
    {
        return $this->write(__FUNCTION__, 'mono', $font);
    }

    public function serifFont(Font $font): self
    {
        return $this->write(__FUNCTION__, 'serif', $font);
    }

    public function density(Density $density): self
    {
        return $this->show(__FUNCTION__, $density);
    }

    /** The theme of a user who chose none. The system's, unless set. */
    public function defaultThemeMode(ThemeMode $mode): self
    {
        $this->plugins->sets(__FUNCTION__);
        $this->look->mode = $mode;

        return $this;
    }

    /** Takes the choice of a theme out of the user menu, and shows the default to everyone. */
    public function withoutThemeSwitcher(): self
    {
        $this->look->isModeFixed = true;

        return $this->show(__FUNCTION__, true);
    }

    /** Names the application's environment at the top of the panel, everywhere but in production. */
    public function environmentIndicator(): self
    {
        return $this->environmentIndicatorUsing(static fn (string $environment): ?EnvironmentIndicator => $environment === 'production' ? null : EnvironmentIndicator::of($environment));
    }

    /** @param Closure(string): ?EnvironmentIndicator $indicator By the environment's name. Null shows none. */
    public function environmentIndicatorUsing(Closure $indicator): self
    {
        $this->plugins->sets('environmentIndicator');
        $this->look->environment = $indicator;

        return $this;
    }

    /** Shows another icon at a place of the panel's own, such as the dashboard's item. */
    public function icon(IconAlias $place, Icon|CustomIcon $icon): self
    {
        $this->plugins->sets("icon({$place->value})");
        $this->look->icons[$place->value] = $icon;

        return $this;
    }

    /** Draws the set's icons, and shows those that it gives the panel's places. A later set wins. */
    public function iconSet(IconSet $set): self
    {
        $this->look->draw($set);

        return $this;
    }

    /** @param string $path The application's own build of the panel's stylesheet, in the public directory, in place of the renderer's: `/build/halogen/theme.css`. */
    public function theme(string $path): self
    {
        $this->plugins->sets(__FUNCTION__);
        if (preg_match('~^/(?!/)[^?#\\\\\s]+\.css$~D', $path) !== 1 || str_contains($path, '..')) {
            throw new InvalidArgumentException("The theme [{$path}] is no stylesheet of the public directory: give its path, such as `/build/halogen/theme.css`.");
        }
        $this->look->theme = $path;

        return $this;
    }

    /** Lays a package's theme over the panel's stylesheet. A later one lies over it, and the panel's own colors and fonts over both. */
    public function themePreset(Theme $theme): self
    {
        $this->look->layer($theme);

        return $this;
    }

    /** The width of the pages without a sidebar, such as the login. */
    public function simplePageMaxContentWidth(Width $width): self
    {
        return $this->show(__FUNCTION__, $width);
    }

    private function show(string $setting, bool|string|Density|Width $value): self
    {
        $this->plugins->sets($setting);
        $this->shell[$setting] = $value;

        return $this;
    }

    /** @param 'sans'|'mono'|'serif' $kind */
    private function write(string $setting, string $kind, Font $font): self
    {
        $this->plugins->sets($setting);
        $this->look->fonts[$kind] = $font;

        return $this;
    }

    /** @param class-string<Renderer> $renderer */
    public function renderer(string $renderer): self
    {
        $this->plugins->hostSets(__FUNCTION__);
        $this->renderer = new $renderer;

        return $this;
    }

    /** The guard of `config/auth.php` that the users log in to. The application's default, unless set. One that isn't Laravel's session guard needs `withoutLogin()`. */
    public function guard(string $guard): self
    {
        $this->plugins->hostSets(__FUNCTION__);
        $this->guard = $guard;

        return $this;
    }

    /** The ability that lets a user in, as `Gate::define()` names it. Only a user whom it allows opens the panel. */
    public function accessFor(string $ability): self
    {
        $this->plugins->hostSets(__FUNCTION__);
        $this->access = $ability;

        return $this;
    }

    /**
     * Runs before each check of a policy or of the gate, for a user logged in: true allows, false refuses, and null leaves it to
     * the policy. The first that answers wins, and none receives the record.
     *
     * @template TUser of Authenticatable
     *
     * @param  Closure(TUser, PolicyAbility): ?bool  $authorize
     */
    public function authorizeUsing(Closure $authorize): self
    {
        /** @var Closure(Authenticatable, PolicyAbility): ?bool $authorize */
        $this->extensions->authorizers[] = $authorize;

        return $this;
    }

    /** @param class-string<Login> $page Takes the place of the panel's login page. */
    public function login(string $page): self
    {
        $this->plugins->hostSets(__FUNCTION__);
        $this->accounts['login'] = $page;

        return $this;
    }

    /** The column of the users' table that they log in with. `email`, unless set. Give it a unique index. */
    public function loginField(string $column): self
    {
        $this->plugins->hostSets(__FUNCTION__);
        $this->accounts['loginField'] = $column;

        return $this;
    }

    /** Leaves the login to the application's own page, its `login` route, which has to lead back to the intended URL. */
    public function withoutLogin(): self
    {
        $this->plugins->hostSets(__FUNCTION__);
        $this->accounts['login'] = null;

        return $this;
    }

    /**
     * Leaves the login page its `socialLogin()` and `passkeyLogin()` buttons alone, and takes a password nowhere in the panel: a
     * user confirms that it's them with their second factor, or by logging in again. Leave out `passwordReset()` and
     * `registration()`.
     */
    public function withoutPasswordLogin(): self
    {
        $this->plugins->hostSets(__FUNCTION__);
        $this->accounts['hasPasswordLogin'] = false;

        return $this;
    }

    /**
     * Emails a link to a user who forgot their password. A reset ends their access tokens and connected clients in every
     * panel, and a change on the profile keeps them. The users' model is Laravel's `CanResetPassword`.
     */
    public function passwordReset(): self
    {
        return $this->passwordResetPages(RequestPasswordReset::class, ResetPassword::class);
    }

    /**
     * @param  class-string<RequestPasswordReset>  $request
     * @param  class-string<ResetPassword>  $reset
     */
    public function passwordResetPages(string $request, string $reset): self
    {
        $this->plugins->hostSets(__FUNCTION__);
        $this->accounts['requestPasswordReset'] = $request;
        $this->accounts['resetPassword'] = $reset;

        return $this;
    }

    /** @param class-string<Registration<*>> $page Where a guest creates an account. */
    public function registration(string $page): self
    {
        $this->plugins->hostSets(__FUNCTION__);
        $this->accounts['registration'] = $page;

        return $this;
    }

    /** Keeps a user out until they open the link sent to their address. The users' model is Laravel's `MustVerifyEmail`. */
    public function emailVerification(): self
    {
        $this->plugins->hostSets(__FUNCTION__);
        $this->accounts['verifiesEmail'] = true;

        return $this;
    }

    /** @param class-string<FormPage<*>> $page The user's own page, which leads the user menu and changes their password. */
    public function profile(string $page): self
    {
        $this->plugins->hostSets(__FUNCTION__);
        $this->accounts['profile'] = $page;

        return $this;
    }

    /**
     * Lets users ask for another email address with `EmailChange::request()`, as from their `profile()`'s `submit()`. The new
     * address gets a link that makes the change, and the old one a link that keeps it, for 24 hours. The user model implements
     * `MustVerifyEmail`.
     */
    public function emailChangeVerification(): self
    {
        $this->plugins->hostSets(__FUNCTION__);
        $this->accounts['verifiesEmailChanges'] = true;

        return $this;
    }

    /**
     * Logs users in with an account that they have elsewhere, through Laravel Socialite, and the second factor that they set
     * up here. The user model implements `HasSocialLogin`, which finds the user of an account. A button shows once
     * `config/services.php` has the client of its provider.
     *
     * @param  list<SocialProvider>  $providers
     */
    public function socialLogin(array $providers): self
    {
        $this->plugins->hostSets(__FUNCTION__);
        $this->accounts['socialProviders'] = $providers !== [] ? $providers : throw new InvalidArgumentException('`socialLogin()` needs a provider, as in `SocialProvider::make(\'github\')`.');

        return $this;
    }

    /** Lets the users whose `canImpersonate()` allows it open the panel as another, with an `ImpersonateAction` on the resource of its users. */
    public function impersonation(): self
    {
        $this->plugins->hostSets(__FUNCTION__);
        $this->accounts['impersonates'] = true;

        return $this;
    }

    /**
     * Opens the lists and the View pages to people without an account, for each resource whose policy takes a `?User` in
     * `viewAny()` and `view()`. Everything else asks them to log in.
     */
    public function guestAccess(): self
    {
        $this->plugins->hostSets(__FUNCTION__);
        $this->accounts['admitsGuests'] = true;

        return $this;
    }

    /** Asks for a second factor besides the password, which users add on their `profile()`. */
    public function multiFactorAuthentication(MultiFactorAuthentication $factors): self
    {
        $this->plugins->hostSets(__FUNCTION__);
        $this->accounts['multiFactor'] = $factors;

        return $this;
    }

    /**
     * Offers "Log in with a passkey" on the login page and in its field's autofill. A passkey that the user added on their
     * profile logs them in without a password, past the second factor, since it proves the device and its fingerprint or PIN.
     */
    public function passkeyLogin(): self
    {
        $this->plugins->hostSets(__FUNCTION__);
        $this->accounts['hasPasskeyLogin'] = true;

        return $this;
    }

    /** For how long a confirmed password stands. `auth.password_timeout`, unless set. */
    public function passwordConfirmation(int $seconds): self
    {
        $this->plugins->hostSets(__FUNCTION__);
        if ($seconds < 1) {
            throw new InvalidArgumentException('A password confirmation stands for at least a second.');
        }
        $this->accounts['confirmationSeconds'] = $seconds;

        return $this;
    }

    /** Logs out a user who has done nothing for so long. The panel warns them a minute before, and doesn't offer "Remember me". */
    public function idleTimeout(int $seconds): self
    {
        $this->plugins->hostSets(__FUNCTION__);
        if ($seconds < 120) {
            throw new InvalidArgumentException('idleTimeout() takes at least 120 seconds, since the panel warns the user a minute before.');
        }
        $this->accounts['idleSeconds'] = $seconds;

        return $this;
    }

    /**
     * Logs out a user whose login has lasted for so long, whatever they do. The panel warns them a minute before, and doesn't
     * offer "Remember me".
     */
    public function loginLifetime(int $seconds): self
    {
        $this->plugins->hostSets(__FUNCTION__);
        if ($seconds < 120) {
            throw new InvalidArgumentException('loginLifetime() takes at least 120 seconds, since the panel warns the user a minute before.');
        }
        $this->accounts['lifetimeSeconds'] = $seconds;

        return $this;
    }

    /**
     * Leaves the devices that a user is logged in on out of the profile, such as for an account that several people share: each
     * would see the others' addresses, and could log them out.
     */
    public function withoutDevices(): self
    {
        $this->plugins->hostSets(__FUNCTION__);
        $this->accounts['hasDevices'] = false;

        return $this;
    }

    /** Lets a user delete their own account from the profile, once they confirm their password. */
    public function accountDeletion(): self
    {
        $this->plugins->hostSets(__FUNCTION__);
        $this->accounts['deletesAccounts'] = true;

        return $this;
    }

    /** Lets those delete their account whom the ability allows. The profile gives the others its reason. */
    public function accountDeletionFor(string $ability): self
    {
        $this->accounts['deletionAbility'] = $ability;

        return $this->accountDeletion();
    }

    /**
     * Runs before the user's row goes, in its transaction, such as to hand their records over.
     *
     * @template TUser of Authenticatable
     *
     * @param  Closure(TUser): void  $hook
     */
    public function onAccountDeletion(Closure $hook): self
    {
        $this->plugins->hostSets(__FUNCTION__);
        $this->accounts['onDeletion'] = $hook;

        return $this;
    }

    /**
     * What the panel calls the user, in place of their `name`.
     *
     * @template TUser of Authenticatable
     *
     * @param  Closure(TUser): string  $name
     */
    public function userNameUsing(Closure $name): self
    {
        $this->plugins->sets(__FUNCTION__);
        $this->accounts['userName'] = $name;

        return $this;
    }

    /**
     * The URL of the user's picture. The panel shows their initials without one.
     *
     * @template TUser of Authenticatable
     *
     * @param  Closure(TUser): ?string  $url
     */
    public function userAvatarUsing(Closure $url): self
    {
        $this->plugins->sets(__FUNCTION__);
        $this->accounts['userAvatar'] = $url;

        return $this;
    }

    /** Takes the button that shows a password out of the panel's own password fields. */
    public function withoutRevealablePasswords(): self
    {
        $this->plugins->sets(__FUNCTION__);
        $this->shell['withoutRevealablePasswords'] = true;

        return $this;
    }

    /**
     * How long an answer that depends on an account takes at least, so that its time doesn't tell whether the account
     * exists. 500, unless set. Set it above the slowest check of a password.
     */
    public function timebox(int $milliseconds): self
    {
        $this->plugins->sets(__FUNCTION__);
        if ($milliseconds < 1) {
            throw new InvalidArgumentException('A timebox lasts for at least a millisecond.');
        }
        $this->accounts['timeboxMilliseconds'] = $milliseconds;

        return $this;
    }

    /** How many logins may fail each minute from one network, which many colleagues may share. Five, unless set. */
    public function loginRateLimit(int $perMinute): self
    {
        $this->plugins->hostSets(__FUNCTION__);
        if ($perMinute < 1) {
            throw new InvalidArgumentException('A login rate limit lets at least one login fail each minute.');
        }
        $this->loginRateLimit = $perMinute;

        return $this;
    }

    /** @param list<class-string<Resource<*>>> $resources */
    public function resources(array $resources): self
    {
        $this->resources = [...$this->resources, ...$resources];
        $this->members = [...$this->members, ...$resources];
        $this->plugins->offers($resources);

        return $this;
    }

    /** @param list<class-string<PanelPage>> $pages */
    public function pages(array $pages): self
    {
        $this->pages = [...$this->pages, ...$pages];
        $this->members = [...$this->members, ...$pages];

        return $this;
    }

    /**
     * Adds every resource and page of the directories, after those of `resources()` and `pages()`, by the names of their
     * files:
     *
     *     ->discover(app_path('Admin'))
     *
     * A page that the panel names elsewhere, such as its `profile()`, stays there alone.
     */
    public function discover(string ...$directories): self
    {
        $this->plugins->hostSets(__FUNCTION__);
        $this->discovers = array_values(array_unique([...$this->discovers, ...$directories]));

        return $this;
    }

    /**
     * Widgets that the home dashboard shows after its own, such as a plugin's. A panel without a home shows none of a plugin's.
     *
     * @param  list<class-string<Widget<NoFilters>>|Placement<NoFilters>>  $widgets
     */
    public function widgets(array $widgets): self
    {
        $this->widgets = [...$this->widgets, ...$widgets];
        $this->needsHome = $this->needsHome || ($widgets !== [] && $this->plugins->current === null);

        return $this;
    }

    /**
     * Adds what each plugin brings, in their order:
     *
     *     ->plugins([Redirects::make(PostResource::class)->cluster(WebsiteCluster::class)])
     *
     * @param  list<Plugin>  $plugins
     */
    public function plugins(array $plugins): self
    {
        foreach ($plugins as $plugin) {
            $this->plugins->add($plugin, $this);
        }

        return $this;
    }

    /** Whether the panel added the plugin of the ID, for one that builds on it. */
    public function hasPlugin(string $id): bool
    {
        return isset($this->plugins->all[$id]);
    }

    /** @param list<NavigationGroup> $groups Those of the sidebar, in order. */
    public function navigationGroups(array $groups): self
    {
        $this->navigationGroups = [...$this->navigationGroups, ...$groups];

        return $this;
    }

    /** @param list<NavigationItem> $items Those that the sidebar shows beside the resources' and the pages'. */
    public function navigationItems(array $items): self
    {
        $this->navigationItems = [...$this->navigationItems, ...$items];

        return $this;
    }

    /**
     * Builds the sidebar for each user, in place of the panel's own:
     *
     *     ->navigationUsing(fn (NavigationBuilder $sidebar, User $user) => $sidebar->items([NavigationItem::for(PostResource::class)]))
     *
     * An item of a resource or a page still shows to those who may open it alone.
     *
     * @template TUser of Authenticatable
     *
     * @param  Closure(NavigationBuilder, TUser): NavigationBuilder  $build
     */
    public function navigationUsing(Closure $build): self
    {
        $this->plugins->sets(__FUNCTION__);
        $this->navigationUsing = $build;

        return $this;
    }

    /** @param list<MenuItem> $items Each call adds a group of them to the user menu. */
    public function userMenuItems(array $items): self
    {
        $this->userMenu[] = $items;

        return $this;
    }

    public function userMenuPosition(UserMenuPosition $position): self
    {
        $this->plugins->sets(__FUNCTION__);
        $this->userMenuPosition = $position;

        return $this;
    }

    /** How the sidebar collapses, and its widths. */
    public function sidebar(Sidebar $sidebar): self
    {
        $this->plugins->sets(__FUNCTION__);
        $this->sidebar = $sidebar;

        return $this;
    }

    /** Shows the navigation in a bar at the top, in place of the sidebar. */
    public function topNavigation(): self
    {
        $this->plugins->sets(__FUNCTION__);
        $this->shell['topNavigation'] = true;

        return $this;
    }

    public function withoutNavigation(): self
    {
        $this->plugins->sets(__FUNCTION__);
        $this->shell['withoutNavigation'] = true;

        return $this;
    }

    /** Leaves out the bar above the pages. The user menu and the bell move to the sidebar's foot, and the breadcrumbs to the page. */
    public function withoutTopbar(): self
    {
        $this->plugins->sets(__FUNCTION__);
        $this->shell['withoutTopbar'] = true;

        return $this;
    }

    /** Lets the user leave a form with changes that they didn't save, without a question. */
    public function withoutUnsavedChangesAlerts(): self
    {
        $this->plugins->sets(__FUNCTION__);
        $this->shell['withoutUnsavedChangesAlerts'] = true;

        return $this;
    }

    public function withoutBreadcrumbs(): self
    {
        $this->plugins->sets(__FUNCTION__);
        $this->shell['withoutBreadcrumbs'] = true;

        return $this;
    }

    /** Where a page shows its cluster's pages, or its record's. */
    public function subNavigationPosition(SubNavigationPosition $position): self
    {
        $this->plugins->sets(__FUNCTION__);
        $this->shell['subNavigationPosition'] = $position;

        return $this;
    }

    /** How wide a page's content grows. A page may set its own. */
    public function maxContentWidth(Width $width): self
    {
        $this->plugins->sets(__FUNCTION__);
        $this->shell['maxContentWidth'] = $width;

        return $this;
    }

    /**
     * Loads the host's own components and pages, each built once for the panel's renderer or written as a custom element.
     *
     * @param  list<AssetModule>  $modules
     */
    public function assetModules(array $modules): self
    {
        foreach ($modules as $module) {
            $this->assetModules[] = $module->of($this->plugins->current);
        }

        return $this;
    }

    /** @param string $path One of the application's own in the public directory, such as `/build/print.css`, after the panel's and the asset modules'. */
    public function stylesheet(string $path): self
    {
        $this->extensions->stylesheets[] = $path;

        return $this;
    }

    /** @param list<HookComponent> $components Each follows those that its place already renders. */
    public function renderHooks(array $components): self
    {
        $this->extensions->hooks = [...$this->extensions->hooks, ...$components];

        return $this;
    }

    /**
     * Adds routes for everyone, guests included, under the panel's path, name and middleware.
     *
     * @param  Closure(Router): mixed  $routes
     */
    public function routes(Closure $routes): self
    {
        $this->extensions->routes[] = $routes;

        return $this;
    }

    /**
     * Adds routes for those whom the panel lets in, directly under the panel's path, without the tenant in a panel that has
     * them. They come before the panel's own, so `posts/calendar` is theirs rather than a post's page.
     *
     *     ->authenticatedRoutes(fn (Router $router) => $router->get('broken-links.csv', BrokenLinks::class)->name('broken-links'))
     *
     * @param  Closure(Router): mixed  $routes
     */
    public function authenticatedRoutes(Closure $routes): self
    {
        $this->extensions->authenticatedRoutes[] = $routes;

        return $this;
    }

    /**
     * Adds the same actions, columns or filters to several resources, or opens them to AI. The closure runs for each resource of the panel,
     * whenever its list or a page of its records needs them, and tells them apart by class, by `model()` or by `slug()`.
     *
     * @param  Closure(\Halogen\Resource<*>, ResourceAdditions): mixed  $add
     */
    public function resourcesUsing(Closure $add): self
    {
        $this->extensions->additions[] = new ResourcesUsing($add, $this->plugins->current);

        return $this;
    }

    /**
     * Runs once every service provider has booted.
     *
     * @param  Closure(PanelInfo): void  $callback
     */
    public function onBoot(Closure $callback): self
    {
        $this->extensions->boot[] = $callback;

        return $this;
    }

    /**
     * Adds a part to `halogen:prune`. The closure deletes what is old and returns how many it deleted, and `$name` says what they are, as in `webhook deliveries`.
     *
     * @param  Closure(): int  $prune
     */
    public function onPrune(string $name, Closure $prune): self
    {
        $this->extensions->prune[] = [$name, $prune];

        return $this;
    }

    /** The disk of the panel's own files: the uploads that wait for a save, the exports, the rows that an import couldn't write and the files that actions make. It has to be private. The application's default, unless set. */
    public function filesDisk(string $disk): self
    {
        $this->plugins->hostSets(__FUNCTION__);
        $this->filesDisk = $disk;

        return $this;
    }

    /**
     * Lets the panel's files, and those of an export or an import, be on a public disk, where anyone with a file's URL
     * reads it. Only for a disk whose URLs nobody can guess or list.
     */
    public function allowPublicFilesDisk(): self
    {
        $this->plugins->hostSets(__FUNCTION__);
        $this->security->allowsPublicFilesDisk = true;

        return $this;
    }

    /** How many bytes the uploads of one user may hold before a save takes them. Without it, a limit of 60 a minute and each field's `maxSize()` bound them. */
    public function maxPendingUploadBytes(int $bytes): self
    {
        $this->plugins->hostSets(__FUNCTION__);
        $this->maxPendingUploadBytes = $bytes > 0 ? $bytes : throw new InvalidArgumentException('A user may upload a byte at least.');

        return $this;
    }

    /**
     * How many days the file of a queued export, and that of an import's failed rows, can be downloaded. Seven, unless set.
     * `halogen:prune` deletes them after that.
     */
    public function exportsRetention(int $days): self
    {
        $this->plugins->sets(__FUNCTION__);
        $this->exportsRetention = $days > 0 ? $days : throw new InvalidArgumentException('A file is kept for a day at least.');

        return $this;
    }

    /** The panel's language, such as `vi`. The application's, unless set. */
    public function locale(string $locale): self
    {
        $this->plugins->sets(__FUNCTION__);
        $this->languages->locale = $locale;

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
        $this->plugins->sets(__FUNCTION__);
        $this->languages->localeUsing = $locale;

        return $this;
    }

    /**
     * Replaces Halogen's messages in a language, and names the application's columns there as `validation.attributes.{column}`.
     *
     * @param  string  $path  A JSON file of the messages by their keys, as `resources/lang/en.json` has them.
     */
    public function translations(string $locale, string $path): self
    {
        $this->plugins->sets("translations({$locale})");
        $this->languages->translations[Catalogs::tag($locale)] = $path;

        return $this;
    }

    /** The IANA time zone that the panel shows its times in, such as `Asia/Ho_Chi_Minh`. The application's, unless set. */
    public function timezone(string $timezone): self
    {
        $this->plugins->sets(__FUNCTION__);
        if (! Timezone::isKnown($timezone)) {
            throw new InvalidArgumentException("The panel's time zone [{$timezone}] isn't in the IANA database.");
        }
        $this->languages->timezone = $timezone;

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
        $this->plugins->sets(__FUNCTION__);
        $this->languages->timezoneUsing = $timezone;

        return $this;
    }

    /** What each form gives its fields, as in `formDefaults(FormDefaults::make()->withoutSeconds())`. */
    public function formDefaults(FormDefaults $defaults): self
    {
        $this->plugins->sets(__FUNCTION__);
        $this->formDefaults = $defaults;

        return $this;
    }

    /** Where a create leads, unless its resource has a `createPageRedirect()`. The edit page, unless set. */
    public function resourceCreatePageRedirect(RedirectPage $page): self
    {
        $this->plugins->sets(__FUNCTION__);
        $this->createPageRedirect = $page;

        return $this;
    }

    /** Where a save of an edit page leads, unless its resource has an `editPageRedirect()`. The edit page, unless set. */
    public function resourceEditPageRedirect(RedirectPage $page): self
    {
        $this->plugins->sets(__FUNCTION__);
        $this->editPageRedirect = $page;

        return $this;
    }

    private function accounts(): AccountSettings
    {
        $accounts = new AccountSettings(...$this->accounts, ownsSessions: $this->ownsSessions());
        if ($accounts->profile === null && ($accounts->deletesAccounts || $accounts->onDeletion !== null)) {
            throw new LogicException("The [{$this->id}] panel deletes accounts from its profile: name one with `profile()`.");
        }
        if ($accounts->profile === null && $accounts->multiFactor !== null) {
            throw new LogicException("The [{$this->id}] panel's users manage their second factors on their profile: name one with `profile()`.");
        }
        if ($accounts->multiFactor?->order === []) {
            throw new LogicException("The [{$this->id}] panel has multi-factor authentication without a factor: add `app()`, `email()`, `passkeys()` or a `provider()`.");
        }
        if ($accounts->hasPasskeyLogin && ($accounts->login === null || $accounts->multiFactor?->hasPasskeys !== true)) {
            throw new LogicException("The [{$this->id}] panel's `passkeyLogin()` needs its login page and passkeys: leave it out, or add `multiFactorAuthentication(MultiFactorAuthentication::make()->passkeys())`.");
        }
        if ($accounts->socialProviders !== [] && $accounts->login === null) {
            throw new LogicException("The [{$this->id}] panel's `socialLogin()` shows its buttons on the login page: leave out `socialLogin()` or `withoutLogin()`.");
        }
        if (! $accounts->hasPasswordLogin) {
            $this->checkPasswordless($accounts);
        }
        if ($accounts->onDeletion !== null && ! $accounts->deletesAccounts) {
            throw new LogicException("The [{$this->id}] panel has `onAccountDeletion()` and deletes no account: add `accountDeletion()` or `accountDeletionFor()`.");
        }

        return $accounts;
    }

    /** Laravel keeps the ID of the default guard's user in a session's row, and an ID of another provider is someone else. */
    private function ownsSessions(): bool
    {
        $default = config()->string('auth.defaults.guard');
        $guards = array_filter(config()->array('auth.guards'), fn (mixed $guard): bool => is_array($guard) && ($guard['driver'] ?? null) === 'session');

        return ($this->guard ?? $default) === $default && count(array_unique(array_filter(array_column($guards, 'provider'), is_string(...)))) === 1;
    }

    private function checkPasswordless(AccountSettings $accounts): void
    {
        $problem = match (true) {
            $accounts->login === null => 'has no login page of its own: leave out `withoutPasswordLogin()` or `withoutLogin()`.',
            $accounts->login !== Login::class => "never shows the form of [{$accounts->login}]: leave out `login()`.",
            $accounts->resetsPasswords() => 'resets a password that it never asks for: leave out `passwordReset()`.',
            $accounts->registration !== null => 'asks for a password at the sign-up: leave out `registration()`.',
            $accounts->socialProviders === [] && ! $accounts->hasPasskeyLogin => 'has no way to log in: add `socialLogin()` or `passkeyLogin()`.',
            default => null,
        };
        if ($problem !== null) {
            throw new LogicException("The [{$this->id}] panel has `withoutPasswordLogin()` and {$problem}");
        }
    }

    /**
     * Keeps the views that each user saves of a list, in the table of `php artisan vendor:publish --tag=halogen-saved-views-migrations`.
     * A policy's `shareViews` lets a user share them.
     */
    public function savedViews(): self
    {
        $this->savesViews = true;

        return $this;
    }

    /**
     * Lets each user move, add, remove and widen the widgets of a dashboard, and keeps their layout in the table of
     * `php artisan vendor:publish --tag=halogen-dashboard-layouts-migrations`.
     */
    public function dashboardLayouts(): self
    {
        $this->keepsDashboardLayouts = true;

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
        $this->plugins->sets(__FUNCTION__);
        $this->notifications->pollingInterval = $seconds > 0 ? $seconds : throw new InvalidArgumentException('A page polls at most every second. One that never does is `withoutDatabaseNotificationsPolling()`.');

        return $this;
    }

    public function withoutDatabaseNotificationsPolling(): self
    {
        $this->plugins->sets(__FUNCTION__);
        $this->notifications->pollingInterval = null;

        return $this;
    }

    public function databaseNotificationsPosition(DatabaseNotificationsPosition $position): self
    {
        $this->plugins->sets(__FUNCTION__);
        $this->notifications->bell = $position;

        return $this;
    }

    /** Where the toasts show. */
    public function notificationsPosition(NotificationsPosition $position): self
    {
        $this->plugins->sets(__FUNCTION__);
        $this->notifications->toasts = $position;

        return $this;
    }

    /**
     * Tells the open pages of each write in the panel, through the application's default broadcast connection: lists, the
     * sidebar's badges, the widgets that follow a model and open forms load again what changed, each under its user's own
     * checks. Pages listen to a Reverb connection alone, and on any other they poll as they are set to.
     */
    public function broadcasting(): self
    {
        $this->isBroadcasting = true;

        return $this;
    }

    /**
     * Lets users make personal access tokens, which scripts of theirs sign in with. They act as the user, under the
     * policies, and do no more than their scopes say. Their table is `php artisan halogen:install --ai`'s.
     */
    public function accessTokens(): self
    {
        $this->plugins->hostSets(__FUNCTION__);
        $this->hasTokens = true;

        return $this;
    }

    /** The most days before a token expires. 90, unless set. */
    public function maxTokenLifetime(int $days): self
    {
        $this->plugins->hostSets(__FUNCTION__);
        if ($days < 1) {
            throw new InvalidArgumentException('A token lives for at least a day.');
        }
        $this->maxTokenLifetime = $days;

        return $this;
    }

    /** Serves what the resources' `api()` opens as an HTTP API, with its OpenAPI document. */
    public function api(Api $api): self
    {
        $this->plugins->hostSets(__FUNCTION__);
        $this->api = $api;

        return $this;
    }

    /**
     * Serves what the resources' `ai()` opens to AI clients, such as Claude and ChatGPT, over MCP. It runs on `laravel/mcp`.
     */
    public function mcp(Mcp $mcp): self
    {
        $this->plugins->hostSets(__FUNCTION__);
        $this->mcp = $mcp;

        return $this;
    }

    /**
     * Gives the panel's users an assistant, which reads and writes what the resources' `ai()` opens as each of them, and asks
     * before it writes. It runs on `laravel/ai`.
     */
    public function assistant(Assistant $assistant): self
    {
        $this->plugins->hostSets(__FUNCTION__);
        $this->assistant = $assistant;

        return $this;
    }

    /**
     * Lets the users save the screens that the assistant shows them, and open them from the sidebar. Its tables are the
     * assistant's.
     */
    public function screens(): self
    {
        $this->plugins->hostSets(__FUNCTION__);
        $this->keepsScreens = true;

        return $this;
    }

    /**
     * Lets apps such as Claude connect with OAuth 2.1 instead of a token that the user copies. The user chooses on a page
     * of the panel what the app may do as them. Its tables are `php artisan halogen:install --ai`'s.
     */
    public function oauth(OAuthServer $server): self
    {
        $this->plugins->hostSets(__FUNCTION__);
        $this->oauth = $server;

        return $this;
    }

    /** Serves programs alone: the panel has no page, no login and no renderer. */
    public function withoutUi(): self
    {
        $this->plugins->hostSets(__FUNCTION__);
        $this->hasUi = false;

        return $this;
    }

    /**
     * Answers `GET {path}/ready` with a 204 once the database has the tables and the columns that the panel reads and its
     * disk takes a file, and with a 503 before. A load balancer asks it without a session, as often as it likes: the server
     * checks at most every ten seconds, and answers with the last result between. `halogen:doctor` tells what is wrong.
     */
    public function readinessRoute(): self
    {
        $this->hasReadinessRoute = true;

        return $this;
    }

    /**
     * Keeps the documents of the forms' `collaborative()` editors in the table of `php artisan halogen:install --collaboration`,
     * as drafts that reach a record only when somebody saves it.
     */
    public function collaborationDrafts(): self
    {
        $this->collaboration->keepsDrafts = true;

        return $this;
    }

    /** How long a draft stays that nobody edits. `halogen:prune` deletes it after 30 days, unless set. */
    public function collaborationDraftRetention(int $days): self
    {
        $this->plugins->sets(__FUNCTION__);
        $this->collaboration->draftRetention = $days > 0 ? $days : throw new InvalidArgumentException('A draft stays for at least one day.');

        return $this;
    }

    /**
     * Keeps the discussions of the resources and pages whose `hasDiscussions()` is true, in the table of
     * `php artisan halogen:install --discussions`. A message tells the users that it mentions, and a reply those of its
     * thread, under the bell of `databaseNotifications()`.
     *
     * @param  string  ...$search  The columns of the user that a mention is searched in. `name`, unless set.
     */
    public function discussions(string ...$search): self
    {
        $this->collaboration->discussions = new DiscussionSettings($search === [] ? ['name'] : array_values($search));

        return $this;
    }

    /** Emails those whom a message tells for one of the reasons too, once the queue delivered it. */
    public function discussionMail(DiscussionReason ...$reasons): self
    {
        $this->collaboration->discussionMail = array_values($reasons);

        return $this;
    }

    /**
     * Lets each user mute a thread they wrote in, with a button on its first message, and turn the emails of
     * `discussionMail()` off on their profile. A mention tells a user in a muted thread too, and the bell shows what the
     * emails leave out.
     */
    public function discussionMutes(): self
    {
        $this->collaboration->keepsMutes = true;

        return $this;
    }

    /** Leaves the records out of the command palette, which then finds the panel's pages alone. */
    public function withoutGlobalSearch(): self
    {
        $this->plugins->sets(__FUNCTION__);
        $this->globalSearch->isDisabled = true;

        return $this;
    }

    /** Has a global search look for its whole text in one column, where a resource's `splitTerms()` doesn't say otherwise. */
    public function withoutSplitGlobalSearchTerms(): self
    {
        $this->plugins->sets(__FUNCTION__);
        $this->globalSearch->splitsTerms = false;

        return $this;
    }

    /** How long the palette waits after a keystroke before it searches. Half a second, unless set. */
    public function globalSearchDebounce(int $milliseconds): self
    {
        $this->plugins->sets(__FUNCTION__);
        $this->globalSearch->debounce = $milliseconds >= 0 ? $milliseconds
            : throw new InvalidArgumentException('globalSearchDebounce() is under zero.');

        return $this;
    }

    /** What opens the palette. ⌘K, or Ctrl+K, unless set. */
    public function globalSearchKeyBindings(KeyBinding $key, KeyBinding ...$others): self
    {
        $this->plugins->sets(__FUNCTION__);
        $this->globalSearch->keyBindings = [$key, ...array_values($others)];

        return $this;
    }

    /** @param list<class-string<GlobalSearchProvider>> $providers The application's own searches, after the resources' in this order. */
    public function globalSearchProviders(array $providers): self
    {
        $this->globalSearch->providers = [...$this->globalSearch->providers, ...$providers];

        return $this;
    }

    /**
     * Logs who did what to which record: the panel's writes and the runs of its actions, each in its write's transaction, and
     * logins, refusals and transfers. A record's View page shows its timeline to those whom the policy's `viewActivity()`
     * allows, or else its `view()`.
     *
     * @param  class-string<ActivityLogEntry>  $model  One of the application's own keeps the log elsewhere, such as on another connection.
     */
    public function activityLog(string $model = ActivityLogEntry::class): self
    {
        $this->plugins->hostSets(__FUNCTION__);
        $this->activityLog = $model;

        return $this;
    }

    /** Gives those whom the ability lets in the Activity page, with the entries of the records that they may view. */
    public function activityLogPageFor(string $ability): self
    {
        $this->plugins->hostSets(__FUNCTION__);
        $this->activityLogAbility = $ability;

        return $this;
    }

    /**
     * Lets the users of the Activity page who have the ability too export the entries that it shows them. Nobody does, unless
     * set.
     */
    public function activityLogExportFor(string $ability): self
    {
        $this->plugins->hostSets(__FUNCTION__);
        $this->activityLogExportAbility = $ability;

        return $this;
    }

    /** Has `halogen:prune` delete the entries older than this. The log keeps them all, unless set. */
    public function activityLogRetention(int $days): self
    {
        $this->plugins->hostSets(__FUNCTION__);
        $this->activityLogRetention = $days > 0 ? $days : throw new InvalidArgumentException('activityLogRetention() takes a day or more.');

        return $this;
    }

    private function activityLogSettings(): ?ActivityLogSettings
    {
        if ($this->activityLog === null && ($this->activityLogAbility !== null || $this->activityLogExportAbility !== null || $this->activityLogRetention !== null)) {
            throw new LogicException("The [{$this->id}] panel sets up the activity log and keeps none: call activityLog().");
        }
        if ($this->activityLogAbility === null && $this->activityLogExportAbility !== null) {
            throw new LogicException("The [{$this->id}] panel exports an Activity page that it lacks: call activityLogPageFor().");
        }

        return $this->activityLog === null ? null : new ActivityLogSettings($this->activityLog, $this->activityLogAbility, $this->activityLogExportAbility, $this->activityLogRetention);
    }

    /**
     * Allows content from elsewhere on the panel's pages, after what the panel's own needs.
     *
     * @param  array<string>  $sources  Such as `https://cdn.example.com`.
     */
    public function contentSecurityPolicy(Directive $directive, array $sources): self
    {
        if ($directive === Directive::FrameAncestors) {
            $this->plugins->hostSets('contentSecurityPolicy(Directive::FrameAncestors)');
        }
        $this->security->contentSecurityPolicy = $this->security->contentSecurityPolicy->allow($directive, $sources);

        return $this;
    }

    /**
     * Allows the addresses that serve the files of a disk to the panel's images, audio and video: its public URL's and, for a
     * private bucket, the one that signs its temporary URLs. A local disk needs no call, since the application serves its files.
     */
    public function contentSecurityPolicyDisk(string $disk): self
    {
        $this->security->contentSecurityPolicy = $this->security->contentSecurityPolicy->allowDisk($disk);

        return $this;
    }

    /** Writes to the application's log what the browsers refuse, without the page's query. */
    public function contentSecurityPolicyReportToPanel(): self
    {
        $this->plugins->sets('contentSecurityPolicyReportTo');
        $this->security->contentSecurityPolicy = $this->security->contentSecurityPolicy->reportToPanel();

        return $this;
    }

    /** Sends what the browsers refuse to a reporting service, in place of the panel's log. */
    public function contentSecurityPolicyReportTo(string $url): self
    {
        $this->plugins->sets('contentSecurityPolicyReportTo');
        $this->security->contentSecurityPolicy = $this->security->contentSecurityPolicy->reportTo($url);

        return $this;
    }

    /** Has the browsers report what the policy would refuse, and refuse nothing. */
    public function contentSecurityPolicyReportOnly(): self
    {
        $this->plugins->hostSets(__FUNCTION__);
        $this->security->contentSecurityPolicy = $this->security->contentSecurityPolicy->reportOnly();

        return $this;
    }

    /**
     * How many seconds a write or a visit holds its session at most, while others of the session wait. Ten, unless set. The
     * lock is in the session's `block_store`, or in the default cache store.
     */
    public function sessionLock(int $seconds): self
    {
        $this->plugins->hostSets(__FUNCTION__);
        $this->security->sessionLock = new SessionLock($seconds, ($this->security->sessionLock ?? new SessionLock)->wait);

        return $this;
    }

    /** How many seconds a request waits for another of its session before a `423 Locked` answers it. Ten, unless set. */
    public function sessionLockWait(int $seconds): self
    {
        $this->plugins->hostSets(__FUNCTION__);
        $this->security->sessionLock = new SessionLock(($this->security->sessionLock ?? new SessionLock)->seconds, $seconds);

        return $this;
    }

    /** Lets the writes of one session overlap, so that the one that ends last undoes what another put in the session. */
    public function withoutSessionLock(): self
    {
        $this->plugins->hostSets(__FUNCTION__);
        $this->security->sessionLock = null;

        return $this;
    }

    /**
     * Renders the panel's pages on the server, through Inertia's server-side rendering, so that the first document holds the
     * page's rows and fields. Run `php artisan halogen:ssr` on each deploy, and keep `php artisan inertia:start-ssr` running.
     */
    public function ssr(): self
    {
        $this->plugins->hostSets(__FUNCTION__);
        $this->rendersOnServer = true;

        return $this;
    }

    /** Leaves the pages in the browser's history as they are, where they can be read after a logout. */
    public function withoutHistoryEncryption(): self
    {
        $this->plugins->hostSets(__FUNCTION__);
        $this->security->encryptsHistory = false;

        return $this;
    }

    /** @internal */
    public function definition(): PanelDefinition
    {
        $programs = new ProgramSettings($this->api, $this->hasTokens, $this->maxTokenLifetime, $this->oauth, $this->mcp);
        [$resources, $pages, $members] = $this->declared();
        $this->refuseUiOfPrograms($programs, $pages);
        $problems = [...$this->plugins->problems, ...$this->look->problems, ...$this->namespaceProblems()];
        if ($problems !== []) {
            throw new InvalidDeclarations($problems);
        }

        if ($this->rendersOnServer && $this->hasUi && $this->renderer?->bundle()->serverModule === null) {
            throw new LogicException("The [{$this->id}] panel's renderer has no module that ssr() renders its pages with. Remove ssr(), or choose a renderer that draws on the server.");
        }

        return new PanelDefinition(
            id: $this->id,
            path: $this->path,
            brandName: $this->brandName,
            renderer: $this->hasUi ? $this->renderer?->bundle()
                ?? throw new LogicException("The [{$this->id}] panel has no renderer: choose one with `renderer()`.") : null,
            rendererClass: $this->hasUi ? $this->renderer::class : null,
            guard: $this->guard ?? config()->string('auth.defaults.guard'),
            access: $this->access
                ?? throw new LogicException("The [{$this->id}] panel lets nobody in: name the ability that does with `accessFor()`."),
            loginRateLimit: $this->loginRateLimit,
            tenant: $this->tenant,
            resources: $resources,
            pages: $pages,
            members: $members,
            navigation: new Navigation($this->navigationGroups, $this->navigationItems, $this->userMenu, $this->navigationUsing, $this->userMenuPosition),
            sidebar: $this->sidebar ?? Sidebar::make(),
            assetModules: $this->assetModules,
            extensions: $this->extensions,
            shell: $this->shell,
            filesDisk: $this->filesDisk ?? config()->string('filesystems.default'),
            exportsRetention: $this->exportsRetention,
            formDefaults: $this->formDefaults,
            accounts: $this->accounts(),
            notifications: $this->notifications,
            globalSearch: $this->globalSearch,
            activityLog: $this->activityLogSettings(),
            widgets: $this->widgets,
            needsHome: $this->needsHome,
            savesViews: $this->savesViews,
            keepsDashboardLayouts: $this->keepsDashboardLayouts,
            plugins: $this->plugins,
            look: $this->look,
            isBroadcasting: $this->isBroadcasting,
            serving: $this->serving,
            tenancy: $this->tenancy,
            languages: $this->languages,
            collaboration: $this->collaboration,
            security: $this->security,
            programs: $programs,
            assistant: $this->assistant,
            keepsScreens: $this->keepsScreens,
            hasReadinessRoute: $this->hasReadinessRoute,
            createPageRedirect: $this->createPageRedirect,
            editPageRedirect: $this->editPageRedirect,
            maxPendingUploadBytes: $this->maxPendingUploadBytes,
            rendersOnServer: $this->rendersOnServer,
            discovers: $this->discovers,
        );
    }

    /** @return array{list<class-string<Resource<*>>>, list<class-string<PanelPage>>, list<class-string>} With those that `discover()` finds, and both in the order that they came. */
    private function declared(): array
    {
        [$resources, $pages, $members] = [$this->resources, $this->pages, $this->members];
        $placed = [$this->accounts['profile'] ?? null, $this->tenancy->registration, $this->tenancy->profile];
        foreach (app(Discovery::class)->in($this->discovers) as $class) {
            if (is_subclass_of($class, Resource::class)) {
                $resources[] = $members[] = $class;
            } elseif (is_subclass_of($class, PanelPage::class) && ! in_array($class, $placed, true)) {
                $pages[] = $members[] = $class;
            }
        }

        return [array_values(array_unique($resources)), array_values(array_unique($pages)), array_values(array_unique($members))];
    }

    /**
     * A setting of a page that the panel doesn't have would do nothing.
     *
     * @param  list<class-string<PanelPage>>  $pages
     */
    private function refuseUiOfPrograms(ProgramSettings $programs, array $pages): void
    {
        if ($this->hasUi) {
            return;
        }
        if (! $programs->servesPrograms()) {
            throw new LogicException("The [{$this->id}] panel is withoutUi() and serves no programs: add `api()` or `mcp()` to it.");
        }
        $shown = array_keys(array_filter([
            'renderer()' => $this->renderer !== null,
            'pages()' => $pages !== [],
            'widgets()' => $this->widgets !== [],
            'navigationItems()' => $this->navigationItems !== [],
            'userMenuItems()' => $this->userMenu !== [],
            'oauth()' => $this->oauth !== null,
            'assistant()' => $this->assistant !== null,
            'screens()' => $this->keepsScreens,
            'broadcasting()' => $this->isBroadcasting,
            'ssr()' => $this->rendersOnServer,
            'its accounts' => array_diff_key($this->accounts, ['verifiesEmail' => true]) !== [],
        ]));
        if ($shown !== []) {
            throw new LogicException("The [{$this->id}] panel is withoutUi(), and has no page for ".implode(' and ', $shown).'. Leave them out.');
        }
    }

    /** @return list<string> */
    private function namespaceProblems(): array
    {
        $directories = $problems = [];
        foreach ($this->assetModules as $module) {
            if ($module->directory === null) {
                continue;
            }
            $directories[$module->namespace()] ??= $module->directory;
            if (isset($this->look->presets[$module->namespace()]) || realpath($directories[$module->namespace()]) !== realpath($module->directory)) {
                $problems[] = "assetModules(): two packages serve their files under [{$module->namespace()}]. Give one another namespace.";
            }
        }

        return $problems;
    }
}
