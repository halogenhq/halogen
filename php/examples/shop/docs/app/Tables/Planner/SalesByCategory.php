<?php

declare(strict_types=1);

namespace Docs\Tables\Planner;

// #region tables/planner/widget
use App\Models\Product;
use Halogen\Eloquent\Columns;
use Halogen\Schema\PlannerView;
use Halogen\Widgets\Context;
use Halogen\Widgets\PlannerWidget;
use Halogen\Widgets\WidgetPlanner;

/** @extends PlannerWidget<Product> */
final class SalesByCategory extends PlannerWidget
{
    protected string $resource = ProductResource::class;

    public function heading(Context $context): string
    {
        return 'Sales by category';
    }

    public function content(Context $context, WidgetPlanner $planner, Columns $product): WidgetPlanner
    {
        return $planner->view(PlannerView::Month);
    }
}
// #endregion tables/planner/widget
