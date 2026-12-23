<?php

declare(strict_types=1);

namespace Halogen\Tests\Fixtures\Festival;

use Halogen\Action\DeleteAction;
use Halogen\Action\EditAction;
use Halogen\Eloquent\Columns;
use Halogen\Eloquent\Relation;
use Halogen\Form\FileUpload;
use Halogen\Form\Form;
use Halogen\Form\Repeater;
use Halogen\Form\RichEditor;
use Halogen\Form\TextInput;
use Halogen\RelationManager;
use Halogen\Schema\RichEditorTool as Tool;
use Halogen\Table\Table;
use Halogen\Table\TextColumn;

/** @extends RelationManager<Band, Festival> */
final class BandFestivals extends RelationManager
{
    /** Whether the form takes files, which the boot check refuses. */
    public static bool $attaches = false;

    public function relationship(Columns $owner): Relation
    {
        return $owner->festivals;
    }

    public function form(Columns $columns): Form
    {
        return Form::make([
            TextInput::make($columns->title)->required(),
            RichEditor::make($columns->programme)
                ->toolbarButtons([[Tool::Bold, Tool::CustomBlocks, ...(self::$attaches ? [Tool::AttachFiles] : [])]])
                ->customBlocks(BandCard::class)
                ->mentions(Band::class, fn (Columns $band) => $band->name),
            Repeater::hasMany($columns->slots, fn (Columns $slot): array => [
                TextInput::make($slot->title)->required(),
                ...(self::$attaches ? [FileUpload::make($slot->poster)->disk('local')] : []),
            ]),
        ]);
    }

    public function table(Columns $columns): Table
    {
        return Table::make([TextColumn::make($columns->title)])->recordActions([EditAction::make(), DeleteAction::make()]);
    }
}
