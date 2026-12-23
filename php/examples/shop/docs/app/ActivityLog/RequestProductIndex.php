<?php

declare(strict_types=1);

namespace Docs\ActivityLog;

// #region resources/activity-log/7
use App\Admin\ProductResource;
use App\Models\Product;
use App\Models\User;
use Halogen\ActivityLog\ActivityLog;
use Illuminate\Contracts\Queue\ShouldQueue;
use Illuminate\Foundation\Queue\Queueable;

final class RequestProductIndex implements ShouldQueue
{
    use Queueable;

    public function __construct(private readonly Product $product, private readonly User $actor) {}

    public function handle(ActivityLog $log): void
    {
        $log->record('index_requested', ProductResource::class, $this->product, $this->actor->id, panel: 'admin');
    }
}
// #endregion resources/activity-log/7
