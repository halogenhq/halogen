<?php

declare(strict_types=1);

namespace Docs\Integrations\Restocked;

use App\Models\Product;
use Docs\Modals\Restock;
use Halogen\Ai\ActionTool;
use Halogen\Ai\AiAccess;
use Halogen\Eloquent\Columns;
use Halogen\Form\Form;
use Halogen\Form\TextInput;
use Halogen\Resource;
use Halogen\Table\Table;
use Halogen\Table\TextColumn;

/** @extends \Halogen\Resource<Product> */
final class ProductResource extends Resource
{
    protected string $model = Product::class;

    public function form(Columns $product): Form
    {
        return Form::make([
            TextInput::make($product->name)->required(),
            TextInput::make($product->price)->required()->minValue(0),
        ]);
    }

    public function table(Columns $product): Table
    {
        return Table::make([TextColumn::make($product->name)])->recordActions([Restock::class]);
    }

    // #region integrations/resource-access/describe-action
    public function ai(Columns $product): AiAccess
    {
        return AiAccess::read()->actionTool(
            Restock::class,
            ActionTool::make()
                ->description('Add a delivery to the stock. A carton holds 12 units.')
                ->input(fn (Delivery $delivery): array => ['quantity' => $delivery->cartons * 12]),
        );
    }
    // #endregion integrations/resource-access/describe-action
}
