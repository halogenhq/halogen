<?php

declare(strict_types=1);

namespace Docs\Pages\Confirmed;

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
        ]);
    }

    public function table(Columns $product): Table
    {
        return Table::make([
            TextColumn::make($product->name)->searchable(),
        ]);
    }

    // #region resources/editing-records/message
    public static function saved(string $name, bool $isActive): Notification
    {
        return Notification::make('Product saved')
            ->status(Status::Success)
            ->body($isActive ? "{$name} is live in the store." : $name);
    }
    // #endregion resources/editing-records/message

    // #region resources/pages/edit-page-3
    #[\Override]
    public function savedNotification(Model $product, Notification $notification): Notification
    {
        return self::saved($product->name, $product->status === ProductStatus::Active);
    }
    // #endregion resources/pages/edit-page-3
}
