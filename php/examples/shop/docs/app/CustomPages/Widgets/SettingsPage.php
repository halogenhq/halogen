<?php

declare(strict_types=1);

namespace Docs\CustomPages\Widgets;

use App\Admin\Widgets\OrdersByStatus;
use App\Admin\Widgets\ShopOverview;
use Halogen\Action\NoInput;
use Halogen\Eloquent\Columns;
use Halogen\Form\Form;
use Halogen\Page;

/** @extends Page<NoInput> */
final class SettingsPage extends Page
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

    // #region panels/pages/widgets
    public function headerWidgets(): array
    {
        return [ShopOverview::class];
    }

    public function footerWidgets(): array
    {
        return [OrdersByStatus::class];
    }
    // #endregion panels/pages/widgets
}
