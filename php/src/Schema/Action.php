<?php

declare(strict_types=1);

namespace Halogen\Schema;

final readonly class Action extends WireObject implements ActionItem
{
    /**
     * @param  list<Action>|Absent  $extraFooterActions
     * @param  Map<mixed>|Absent  $optimistic
     * @param  list<Component>|Absent  $schema
     */
    public function __construct(
        public string $label,
        public string $name,
        public bool $requiresConfirmation,
        public NavigationBadge|Absent $badge = Absent::Property,
        public bool|Absent $close = Absent::Property,
        public Color|CustomColor|Absent $color = Absent::Property,
        public bool|Absent $countBadge = Absent::Property,
        public bool|Absent $deselectRecordsAfterCompletion = Absent::Property,
        public array|Absent $extraFooterActions = Absent::Property,
        public CustomIcon|Icon|Absent $icon = Absent::Property,
        public IconPosition|Absent $iconPosition = Absent::Property,
        public bool|Absent $inModal = Absent::Property,
        public string|Absent $keyBindings = Absent::Property,
        public ContainerSize|Absent $labeledFrom = Absent::Property,
        public bool|Absent $markAsRead = Absent::Property,
        public bool|Absent $markAsUnread = Absent::Property,
        public Alignment|Absent $modalAlignment = Absent::Property,
        public Infolist|Absent $modalContent = Absent::Property,
        public string|Absent $modalDescription = Absent::Property,
        public string|Absent $modalHeading = Absent::Property,
        public CustomIcon|Icon|Absent $modalIcon = Absent::Property,
        public Color|CustomColor|Absent $modalIconColor = Absent::Property,
        public string|Absent $modalSubmitActionLabel = Absent::Property,
        public Width|Absent $modalWidth = Absent::Property,
        public bool|Absent $openUrlInNewTab = Absent::Property,
        public Map|Absent $optimistic = Absent::Property,
        public bool|Absent $outlined = Absent::Property,
        public bool|Absent $queued = Absent::Property,
        public bool|Absent $recordModal = Absent::Property,
        public bool|Absent $requiresPasswordConfirmation = Absent::Property,
        public bool|Absent $requiresVersion = Absent::Property,
        public bool|Absent $resourceAction = Absent::Property,
        public string|Absent $runUrl = Absent::Property,
        public array|Absent $schema = Absent::Property,
        public string|Absent $selectedRecordsField = Absent::Property,
        public ActionSize|Absent $size = Absent::Property,
        public bool|Absent $slideOver = Absent::Property,
        public SlideOverPosition|Absent $slideOverPosition = Absent::Property,
        public bool|Absent $stickyModalFooter = Absent::Property,
        public bool|Absent $stickyModalHeader = Absent::Property,
        public string|Absent $tooltip = Absent::Property,
        public string|Absent $url = Absent::Property,
        public ActionView|Absent $view = Absent::Property,
        public bool|Absent $withoutClosingByClickingAway = Absent::Property,
    ) {}
}
