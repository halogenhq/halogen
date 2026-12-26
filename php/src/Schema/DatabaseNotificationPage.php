<?php

declare(strict_types=1);

namespace Halogen\Schema;

/** @internal */
final readonly class DatabaseNotificationPage extends WireObject
{
    /**
     * @param  list<DatabaseNotification>  $data
     * @param  Map<list<IconElement>>|Absent  $iconNodes
     */
    public function __construct(
        public array $data,
        public Map|Absent $iconNodes = Absent::Property,
    ) {}
}
