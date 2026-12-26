<?php

declare(strict_types=1);

namespace Halogen\Schema;

/** @internal */
final readonly class AssistantPanel extends WireObject
{
    /** @param  list<string>|Absent  $suggestions */
    public function __construct(
        public string $conversationsUrl,
        public bool|Absent $canShareScreens = Absent::Property,
        public string|Absent $description = Absent::Property,
        public string|Absent $keyBindings = Absent::Property,
        public string|Absent $screensUrl = Absent::Property,
        public array|Absent $suggestions = Absent::Property,
    ) {}
}
