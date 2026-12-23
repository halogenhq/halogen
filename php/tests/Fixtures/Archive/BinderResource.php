<?php

declare(strict_types=1);

namespace Halogen\Tests\Fixtures\Archive;

use Halogen\Eloquent\Column;
use Halogen\Eloquent\Columns;
use Halogen\Form\FileUpload;
use Halogen\Form\Form;
use Halogen\Form\TextInput;
use Halogen\Navigation\SubNavigationPage;
use Halogen\Resource;
use Halogen\Table\ImageColumn;
use Halogen\Table\Table;
use Halogen\Table\TextColumn;

/** @extends \Halogen\Resource<Binder> */
final class BinderResource extends Resource
{
    protected string $model = Binder::class;

    public function isSimple(): bool
    {
        return true;
    }

    public function recordTitle(Columns $binder): Column
    {
        return $binder->name;
    }

    public function form(Columns $binder): Form
    {
        return Form::make([
            TextInput::make($binder->name)->required(),
            FileUpload::make($binder->label)->disk('local')->directory('labels')->downloadable()->openable(),
        ]);
    }

    public function table(Columns $binder): Table
    {
        return Table::make([TextColumn::make($binder->name), ImageColumn::make($binder->label)->alt('Label')->disk('local')]);
    }

    public function recordSubNavigation(): array
    {
        return [SubNavigationPage::relation(InnerBinders::class)];
    }
}
