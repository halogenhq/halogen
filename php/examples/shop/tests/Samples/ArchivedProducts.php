<?php

declare(strict_types=1);

namespace Tests\Samples;

use App\Admin\ProductResource;
use Docs\QueuedActions;
use Tests\ServesPanel;

/** The products of the page on queued actions. */
final class ArchivedProducts
{
    public static function serve(): void
    {
        app()->bind(ProductResource::class, QueuedActions\ProductResource::class);
        ServesPanel::serve(ServesPanel::panel()->databaseNotifications()->resources([ProductResource::class]));
    }
}
