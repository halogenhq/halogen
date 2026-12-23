<?php

declare(strict_types=1);

namespace Docs\RecordPages\Shelf;

// #region resources/record-pages/2
use App\Models\Category;
use App\Models\Product;
use Halogen\Action\Input;
use Halogen\Eloquent\Columns;
use Halogen\Form\FileUpload;
use Halogen\Form\Form;
use Halogen\Form\Select;
use Halogen\Form\TextInput;
use Halogen\Notification;
use Halogen\RecordFormPage;
use Halogen\Schema\Icon;
use Illuminate\Database\Eloquent\Model;

/** @extends RecordFormPage<Product, Shelf> */
final class ShelfPage extends RecordFormPage
{
    protected string $data = Shelf::class;

    public function navigationIcon(): Icon
    {
        return Icon::Warehouse;
    }

    public function form(Columns $shelf): Form
    {
        return Form::make([
            TextInput::make($shelf->sku)
                ->label('SKU')
                ->required()
                ->maxLength(32)
                ->uniqueIn((new Columns(Product::class))->sku),
            Select::records($shelf->category_id, Category::class, fn (Columns $category) => $category->name)
                ->label('Category')
                ->required(),
            FileUpload::make($shelf->manual)
                ->disk('public')
                ->directory('manuals')
                ->acceptedFileTypes('application/pdf'),
        ]);
    }

    public function mount(Model $product): Input
    {
        return new Shelf($product->sku, $product->category_id, $product->manual);
    }

    public function submit(Model $product, Input $shelf): ?Notification
    {
        $product->forceFill([
            'sku' => $shelf->sku,
            'category_id' => $shelf->category_id,
            'manual' => $shelf->manual,
        ])->save();

        return null;
    }
}
// #endregion resources/record-pages/2
