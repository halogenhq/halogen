<?php

declare(strict_types=1);

namespace Docs\RecordPages\Search;

use App\Models\Product;
use Halogen\Action\Input;
use Halogen\Eloquent\Columns;
use Halogen\Form\Form;
use Halogen\Form\Textarea;
use Halogen\RecordPage;
use Halogen\Schema\Icon;
use Halogen\Schema\Width;
use Illuminate\Database\Eloquent\Model;

/** @extends RecordPage<Product, SearchText> */
final class SearchPage extends RecordPage
{
    protected string $data = SearchText::class;

    // #region resources/record-pages/names
    public function title(): string
    {
        return 'Search engines';
    }

    public function slug(): string
    {
        return 'seo';
    }

    public function navigationIcon(): Icon
    {
        return Icon::Search;
    }

    public function subheading(): string
    {
        return 'What people read about the product before they open it.';
    }

    public function maxContentWidth(): Width
    {
        return Width::ThreeXl;
    }
    // #endregion resources/record-pages/names

    // #region resources/record-pages/heading
    public function heading(Model $product, Input $text): string
    {
        return "{$product->name} on search engines";
    }
    // #endregion resources/record-pages/heading

    public function form(Columns $text): Form
    {
        return Form::make([Textarea::make($text->description)]);
    }

    public function mount(Model $product): Input
    {
        return new SearchText($product->name);
    }
}
