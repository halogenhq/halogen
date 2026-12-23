<?php

declare(strict_types=1);

namespace Docs\RecordPages;

// #region resources/record-pages/1
use App\Models\Product;
use Halogen\Action\Input;
use Halogen\Eloquent\Columns;
use Halogen\Form\Form;
use Halogen\Form\TextInput;
use Halogen\Notification;
use Halogen\RecordFormPage;
use Halogen\Schema\Icon;
use Halogen\Schema\Status;
use Illuminate\Database\Eloquent\Model;

/** @extends RecordFormPage<Product, StockLevel> */
final class StockPage extends RecordFormPage
{
    protected string $data = StockLevel::class;

    public function navigationIcon(): Icon
    {
        return Icon::Warehouse;
    }

    public function ability(): string
    {
        return 'restock';
    }

    public function submitAbility(): string
    {
        return 'restock';
    }

    public function form(Columns $level): Form
    {
        return Form::make([
            TextInput::make($level->stock)
                ->required()
                ->minValue(0)
                ->suffix('units')
                ->helperText('Count the shelf, then save.'),
        ]);
    }

    public function mount(Model $product): Input
    {
        return new StockLevel($product->stock);
    }

    public function submit(Model $product, Input $level): Notification
    {
        $product->forceFill(['stock' => $level->stock])->save();

        return Notification::make("{$product->name} restocked.")->status(Status::Success);
    }
}
// #endregion resources/record-pages/1
