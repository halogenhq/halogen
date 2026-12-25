<?php

declare(strict_types=1);

namespace Docs\Notifications;

use App\Enums\ProductStatus;
use App\Models\Product;
use Halogen\Eloquent\Column;
use Halogen\Eloquent\Columns;
use Halogen\Form\Form;
use Halogen\Form\TextInput;
use Halogen\Notification;
use Halogen\Resource;
use Halogen\Schema\Status;
use Halogen\Table\Table;
use Halogen\Table\TextColumn;
use Illuminate\Database\Eloquent\Model;

/** @extends \Halogen\Resource<Product> */
final class ProductResource extends Resource
{
    protected string $model = Product::class;

    public function recordTitle(Columns $product): Column
    {
        return $product->name;
    }

    public function form(Columns $product): Form
    {
        return Form::make([
            TextInput::make($product->name)->required()->maxLength(255),
            TextInput::make($product->stock)->required()->minValue(0),
        ]);
    }

    public function table(Columns $product): Table
    {
        return Table::make([
            TextColumn::make($product->name)->sortable()->searchable(),
        ]);
    }

    // #region panels/notifications/toasts-2
    #[\Override]
    public function afterSave(Model $product): void
    {
        if ($product->status === ProductStatus::Active && $product->stock === 0) {
            Notification::make("{$product->name} is out of stock")
                ->body('The store shows it as sold out until you restock it.')
                ->status(Status::Warning)
                ->send();
        }
    }
    // #endregion panels/notifications/toasts-2
}
