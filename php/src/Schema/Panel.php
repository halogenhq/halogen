<?php

declare(strict_types=1);

namespace Halogen\Schema;

/** @internal */
final readonly class Panel extends WireObject
{
    /**
     * @param  list<AssetModule>|Absent  $assetModules
     * @param  list<CreatableResource>|Absent  $creatableResources
     * @param  Map<ErrorNotification>|Absent  $errorNotifications
     * @param  Map<list<IconElement>>|Absent  $iconNodes
     * @param  Map<CustomIcon|Icon>|Absent  $icons
     * @param  list<string>|Absent  $locales
     * @param  list<NavigationGroup>|Absent  $navigation
     * @param  list<RenderHookComponent>|Absent  $renderHooks
     */
    public function __construct(
        public string $brandName,
        public string $catalogUrl,
        public Density $density,
        public string $formattingLocale,
        public string $locale,
        public string $loginField,
        public string $path,
        public Sidebar $sidebar,
        public string $timezone,
        public array|Absent $assetModules = Absent::Property,
        public AssistantPanel|Absent $assistant = Absent::Property,
        public string|Absent $brandLogo = Absent::Property,
        public string|Absent $brandLogoCollapsed = Absent::Property,
        public string|Absent $brandLogoHeight = Absent::Property,
        public Broadcasting|Absent $broadcasting = Absent::Property,
        public array|Absent $creatableResources = Absent::Property,
        public string|Absent $darkModeBrandLogo = Absent::Property,
        public DatabaseNotifications|Absent $databaseNotifications = Absent::Property,
        public EnvironmentIndicator|Absent $environment = Absent::Property,
        public Map|Absent $errorNotifications = Absent::Property,
        public GlobalSearch|Absent $globalSearch = Absent::Property,
        public bool|Absent $hasNavigationBadges = Absent::Property,
        public bool|Absent $hasSavedViews = Absent::Property,
        public string|Absent $homeLabel = Absent::Property,
        public string|Absent|null $homeUrl = Absent::Property,
        public Map|Absent $iconNodes = Absent::Property,
        public Map|Absent $icons = Absent::Property,
        public int|Absent $idleTimeout = Absent::Property,
        public array|Absent $locales = Absent::Property,
        public int|Absent $loginSecondsLeft = Absent::Property,
        public string|Absent $loginUrl = Absent::Property,
        public Width|Absent $maxContentWidth = Absent::Property,
        public array|Absent $navigation = Absent::Property,
        public NotificationsPosition|Absent $notificationsPosition = Absent::Property,
        public string|Absent $passwordConfirmationUrl = Absent::Property,
        public array|Absent $renderHooks = Absent::Property,
        public bool|Absent $reportsActivity = Absent::Property,
        public Width|Absent $simplePageMaxContentWidth = Absent::Property,
        public SubNavigationPosition|Absent $subNavigationPosition = Absent::Property,
        public PanelTenant|Absent|null $tenant = Absent::Property,
        public bool|Absent $topNavigation = Absent::Property,
        public UserMenu|Absent $userMenu = Absent::Property,
        public bool|Absent $withoutBreadcrumbs = Absent::Property,
        public bool|Absent $withoutErrorNotifications = Absent::Property,
        public bool|Absent $withoutNavigation = Absent::Property,
        public bool|Absent $withoutRevealablePasswords = Absent::Property,
        public bool|Absent $withoutThemeSwitcher = Absent::Property,
        public bool|Absent $withoutTopbar = Absent::Property,
        public bool|Absent $withoutUnsavedChangesAlerts = Absent::Property,
    ) {}
}
