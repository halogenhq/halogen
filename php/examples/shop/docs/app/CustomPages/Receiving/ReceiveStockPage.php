<?php

declare(strict_types=1);

namespace Docs\CustomPages\Receiving;

// #region panels/pages/2
use App\Models\Category;
use App\Models\Product;
use Halogen\Action\Input;
use Halogen\Eloquent\Columns;
use Halogen\Form\Form;
use Halogen\Form\Select;
use Halogen\Form\TextInput;
use Halogen\FormPage;
use Halogen\Notification;
use Halogen\Schema\Icon;
use Halogen\Schema\Status;
use Illuminate\Support\Str;

/** @extends FormPage<Arrival> */
final class ReceiveStockPage extends FormPage
{
    protected string $data = Arrival::class;

    public function ability(): string
    {
        return 'create';
    }

    public function abilityModel(): string
    {
        return Product::class;
    }

    public function navigationIcon(): Icon
    {
        return Icon::PackagePlus;
    }

    public function form(Columns $arrival): Form
    {
        $product = new Columns(Product::class);

        return Form::make([
            TextInput::make($arrival->name)->required()->maxLength(255),
            TextInput::make($arrival->sku)->label('SKU')->required()->maxLength(32)->uniqueIn($product->sku),
            Select::records($arrival->category_id, Category::class, fn (Columns $category) => $category->name)
                ->label('Category')
                ->required(),
            TextInput::make($arrival->price)->numeric()->prefix('$')->required()->minValue(0),
        ]);
    }

    public function submit(Input $data): Notification
    {
        (new Product)->forceFill([
            'category_id' => $data->category_id,
            'name' => $data->name,
            'slug' => Str::slug($data->name),
            'sku' => $data->sku,
            'price' => $data->price,
        ])->save();

        return Notification::make('Product received.')->status(Status::Success);
    }
}
// #endregion panels/pages/2
