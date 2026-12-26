<?php

declare(strict_types=1);

namespace Halogen\Tests\Fixtures\Faults;

/** What several resources share, of which some keep an order. */
abstract class AuditedResource extends ShelfResource
{
    public function afterReorder(array $records): void {}
}
