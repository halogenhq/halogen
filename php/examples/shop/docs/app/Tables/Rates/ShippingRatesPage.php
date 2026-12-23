<?php

declare(strict_types=1);

namespace Docs\Tables\Rates;

// #region tables/custom-data/page
use Halogen\Action\NoInput;
use Halogen\Eloquent\Columns;
use Halogen\Form\Form;
use Halogen\Page;

/** @extends Page<NoInput> */
final class ShippingRatesPage extends Page
{
    protected string $data = NoInput::class;

    public function ability(): string
    {
        return 'view-panel';
    }

    public function form(Columns $input): Form
    {
        return Form::make([]);
    }

    public function table(): string
    {
        return CarrierRates::class;
    }
}
// #endregion tables/custom-data/page
