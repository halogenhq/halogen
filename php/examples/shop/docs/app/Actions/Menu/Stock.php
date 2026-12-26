<?php

declare(strict_types=1);

namespace Docs\Actions\Menu;

use App\Admin\Actions\ReorderLowStock;
use Docs\Actions\ArchiveSoldOut;
use Halogen\Action\ActionGroup;
use Halogen\Action\NoInput;
use Halogen\Eloquent\Columns;
use Halogen\Form\Form;
use Halogen\Page;
use Halogen\Schema\DropdownPlacement;
use Halogen\Schema\Icon;

/** @extends Page<NoInput> */
final class Stock extends Page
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

    // #region actions/placing-actions/4
    public function headerActions(): array
    {
        return [
            ActionGroup::make([
                ArchiveSoldOut::class,
                ActionGroup::make([ReorderLowStock::class])->label('Stock'),
            ])
                ->label('Catalog')
                ->icon(Icon::Store)
                ->button()
                ->outlined()
                ->dropdownPlacement(DropdownPlacement::BottomStart),
        ];
    }
    // #endregion actions/placing-actions/4
}
