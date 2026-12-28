<?php

declare(strict_types=1);

namespace Halogen\Schema;

/** @internal */
final readonly class Notification extends WireObject
{
    /**
     * @param  list<Action>|Absent  $actions
     * @param  'persistent'|int|Absent  $duration
     * @param  Map<list<IconElement>>|Absent  $iconNodes
     */
    public function __construct(
        public Status $status,
        public string $title,
        public array|Absent $actions = Absent::Property,
        public string|Absent $body = Absent::Property,
        public string|Absent $bodyHtml = Absent::Property,
        public Color|CustomColor|Absent $color = Absent::Property,
        public string|int|Absent $duration = Absent::Property,
        public CustomIcon|Icon|Absent $icon = Absent::Property,
        public Color|CustomColor|Absent $iconColor = Absent::Property,
        public Map|Absent $iconNodes = Absent::Property,
        public string|Absent $requestId = Absent::Property,
    ) {}
}
