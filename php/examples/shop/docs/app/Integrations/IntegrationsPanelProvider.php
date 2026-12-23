<?php

declare(strict_types=1);

namespace Docs\Integrations;

// #region integrations/http-api/7
use App\Admin\CategoryResource;
use App\Admin\CustomerResource;
use App\Admin\OrderItemResource;
use App\Admin\ProductResource;
use App\Admin\TagResource;
use Halogen\Api\Api;
use Halogen\Panel;
use Halogen\PanelProvider;

final class IntegrationsPanelProvider extends PanelProvider
{
    public function panel(): Panel
    {
        return Panel::make('integrations')
            ->withoutUi()
            ->accessFor('view-panel')
            ->accessTokens()
            ->api(Api::make())
            ->resources([
                OrderResource::class,
                CustomerResource::class,
                OrderItemResource::class,
                ProductResource::class,
                CategoryResource::class,
                TagResource::class,
            ]);
    }
}
// #endregion integrations/http-api/7
