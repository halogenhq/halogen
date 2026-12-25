<?php

declare(strict_types=1);

namespace Halogen\Schema;

/** @internal */
final readonly class SharedProps extends WireObject
{
    /**
     * @param  Map<list<IconElement>>|Absent  $iconNodes
     * @param  Map<NavigationBadge>|null|Absent  $navigationBadges
     * @param  Map<mixed>|Absent  $pageHookProps
     * @param  list<QueuedRun>|null|Absent  $queuedRuns
     * @param  Map<mixed>|null|Absent  $renderHookProps
     * @param  list<TenantItem>|null|Absent  $tenants
     */
    public function __construct(
        public Auth $auth,
        public Panel $panel,
        public DatabaseNotificationPage|Absent|null $databaseNotifications = Absent::Property,
        public Map|Absent $iconNodes = Absent::Property,
        public Map|Absent|null $navigationBadges = Absent::Property,
        public Map|Absent $pageHookProps = Absent::Property,
        public array|Absent|null $queuedRuns = Absent::Property,
        public Map|Absent|null $renderHookProps = Absent::Property,
        public array|Absent|null $tenants = Absent::Property,
        public int|Absent|null $unreadDatabaseNotificationsCount = Absent::Property,
    ) {}
}
