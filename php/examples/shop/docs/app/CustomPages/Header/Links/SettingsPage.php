<?php

declare(strict_types=1);

namespace Docs\CustomPages\Header\Links;

use Halogen\Action\NoInput;
use Halogen\Action\UrlAction;
use Halogen\Eloquent\Columns;
use Halogen\Form\Form;
use Halogen\Page;
use Halogen\Schema\Icon;

/** @extends Page<NoInput> */
final class SettingsPage extends Page
{
    protected string $data = NoInput::class;

    public function ability(): string
    {
        return 'open-admin';
    }

    public function form(Columns $page): Form
    {
        return Form::make([]);
    }

    // #region panels/pages/header-link
    public function headerActions(): array
    {
        return [
            UrlAction::make('Shipping guide')
                ->icon(Icon::BookOpen)
                ->url('https://example.com/shipping')
                ->openUrlInNewTab(),
        ];
    }
    // #endregion panels/pages/header-link
}
