<?php

declare(strict_types=1);

namespace Docs\Widgets\OnResources;

use App\Admin\OrderResource as Orders;
use Halogen\Action\Page;

final class OrderResource extends Orders
{
    public function headerWidgets(): array
    {
        return [OrderValue::make()->on(Page::Index)];
    }
}
