<?php

declare(strict_types=1);

namespace Docs\CustomPages\Report;

// #region panels/pages/4
use App\Models\Product;
use Halogen\Action\NoInput;
use Halogen\Attributes\Navigation;
use Halogen\Eloquent\Columns;
use Halogen\Form\Form;
use Halogen\Page;
use Halogen\Schema\Icon;

/** @extends Page<NoInput> */
#[Navigation(icon: Icon::PackageMinus)]
final class LowStockPage extends Page
{
    protected string $data = NoInput::class;

    public function ability(): string
    {
        return 'viewAny';
    }

    public function abilityModel(): string
    {
        return Product::class;
    }

    public function form(Columns $input): Form
    {
        return Form::make([]);
    }

    public function footerWidgets(): array
    {
        return [LowStock::class];
    }
}
// #endregion panels/pages/4
