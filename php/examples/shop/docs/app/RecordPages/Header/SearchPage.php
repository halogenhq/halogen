<?php

declare(strict_types=1);

namespace Docs\RecordPages\Header;

use App\Models\Product;
use Docs\Actions\ToggleFeatured;
use Docs\RecordPages\Search\SearchText;
use Halogen\Action\EditAction;
use Halogen\Action\UrlAction;
use Halogen\Eloquent\Columns;
use Halogen\Form\Form;
use Halogen\Form\Textarea;
use Halogen\RecordPage;

/** @extends RecordPage<Product, SearchText> */
final class SearchPage extends RecordPage
{
    protected string $data = SearchText::class;

    // #region resources/record-pages/header
    public function headerActions(): array
    {
        return [
            EditAction::make(),
            ToggleFeatured::class,
            UrlAction::make('Open in the shop')
                ->urlUsing(fn (Product $product): string => "https://shop.example.com/{$product->slug}")
                ->openUrlInNewTab(),
        ];
    }

    public function subheading(): string
    {
        return 'What people read about the product before they open it.';
    }

    public function headerWidgets(): array
    {
        return [UnitsSold::class];
    }
    // #endregion resources/record-pages/header

    public function form(Columns $text): Form
    {
        return Form::make([Textarea::make($text->description)]);
    }

    public function mount(Product $product): SearchText
    {
        return new SearchText($product->name);
    }
}
