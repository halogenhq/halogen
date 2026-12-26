<?php

declare(strict_types=1);

namespace Halogen\Tests\Fixtures\Archive;

use Halogen\Action\DeleteAction;
use Halogen\Action\EditAction;
use Halogen\Eloquent\Column;
use Halogen\Eloquent\Columns;
use Halogen\Entries\FileEntry;
use Halogen\Entries\ImageEntry;
use Halogen\Entries\Infolist;
use Halogen\Entries\RepeatableEntry;
use Halogen\Entries\TextEntry;
use Halogen\Form\FileUpload;
use Halogen\Form\Form;
use Halogen\Form\TextInput;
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
        return Table::make([TextColumn::make($binder->name), ImageColumn::make($binder->label)->alt('Label')->disk('local')])
            ->recordActions([Inspect::class, EditAction::make(), DeleteAction::make()]);
    }

    public function infolist(Columns $binder): Infolist
    {
        return Infolist::make([
            FileEntry::make($binder->label)->disk('local'),
            RepeatableEntry::relationship($binder->inner)->schema(Binder::class, fn (Columns $inner): array => [
                TextEntry::make($inner->name),
                ImageEntry::make($inner->label)->alt('Label')->disk('local'),
            ]),
        ]);
    }

    public function relationManagers(): array
    {
        return [InnerBinders::class, BinderPapers::class];
    }
}
