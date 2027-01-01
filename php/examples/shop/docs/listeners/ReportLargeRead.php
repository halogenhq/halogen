<?php

declare(strict_types=1);

namespace App\Listeners;

// #region integrations/mcp-server/tool-called
use Halogen\Events\AiToolCalled;
use Halogen\Schema\ActivityOriginKind;
use Illuminate\Support\Facades\Log;

final class ReportLargeRead
{
    public function handle(AiToolCalled $event): void
    {
        if ($event->origin?->kind === ActivityOriginKind::Mcp && $event->resource === 'orders' && $event->records > 20) {
            Log::warning('An AI app reached many orders.', ['app' => $event->origin->client, 'user' => $event->actor, 'records' => $event->records]);
        }
    }
}
// #endregion integrations/mcp-server/tool-called
