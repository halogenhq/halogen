<?php

declare(strict_types=1);

namespace Halogen\Schema;

/** @internal */
final readonly class PagesShowProps extends WireObject
{
    protected const array SPREADS = ['sharedProps', 'widgetData'];

    /**
     * @param  Map<mixed>  $widgetData
     * @param  Map<NavigationBadge>|Absent  $actionBadges
     * @param  Map<RecordActionState>|Absent  $actionStates
     * @param  list<Breadcrumb>|Absent  $breadcrumbs
     * @param  Map<Map<string>>  $downloadUrls
     * @param  Map<string>  $entryUrls
     * @param  Map<Map<FileDetails>>|Absent  $fileDetails
     * @param  Map<Map<string>>  $fileUrls
     * @param  list<Widget>  $footerWidgets
     * @param  Map<RecordActionState>  $formActions
     * @param  list<Widget>  $headerWidgets
     * @param  Map<Map<list<IconElement>>|list<SelectOption>|string>|null|Absent  $optionLabels
     * @param  list<SubNavigationItem>|Absent  $subNavigation
     * @param  Map<NavigationBadge>|Absent  $subNavigationBadges
     */
    public function __construct(
        public SharedProps $sharedProps,
        public Map $downloadUrls,
        public Map $entryUrls,
        public Map $fileUrls,
        public array $footerWidgets,
        public Map $formActions,
        public array $headerWidgets,
        public bool $isProfile,
        public Page $page,
        public Map $widgetData = new Map,
        public AccountDeletionState|Absent|null $accountDeletion = Absent::Property,
        public Map|Absent $actionBadges = Absent::Property,
        public Map|Absent $actionStates = Absent::Property,
        public AiAccessState|Absent|null $aiAccess = Absent::Property,
        public array|Absent $breadcrumbs = Absent::Property,
        public DevicesState|Absent|null $devices = Absent::Property,
        public Discussion|Absent|null $discussion = Absent::Property,
        public Map|Absent $fileDetails = Absent::Property,
        public MultiFactorAuthenticationState|Absent|null $multiFactorAuthentication = Absent::Property,
        public Map|Absent|null $optionLabels = Absent::Property,
        public ResourceRecord|Absent|null $record = Absent::Property,
        public array|Absent $subNavigation = Absent::Property,
        public Map|Absent $subNavigationBadges = Absent::Property,
        public TableWidgetData|Absent|null $table = Absent::Property,
        public bool|Absent $withoutPasswordLogin = Absent::Property,
    ) {}
}
