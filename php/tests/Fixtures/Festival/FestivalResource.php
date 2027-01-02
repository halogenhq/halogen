<?php

declare(strict_types=1);

namespace Halogen\Tests\Fixtures\Festival;

use Closure;
use Halogen\Action\DeleteAction;
use Halogen\Action\ReplicateAction;
use Halogen\Eloquent\Column;
use Halogen\Eloquent\Columns;
use Halogen\Entries\Infolist;
use Halogen\Entries\TextEntry;
use Halogen\Form\Builder;
use Halogen\Form\BuilderBlock;
use Halogen\Form\FileUpload;
use Halogen\Form\Form;
use Halogen\Form\FormState;
use Halogen\Form\MarkdownEditor;
use Halogen\Form\Repeater;
use Halogen\Form\RichEditor;
use Halogen\Form\Select;
use Halogen\Form\TextInput;
use Halogen\Form\Toggle;
use Halogen\Resource;
use Halogen\Schema\MarkdownEditorTool;
use Halogen\Schema\RichEditorTool as Tool;
use Halogen\Table\Table;
use Halogen\Table\TextColumn;

/** @extends \Halogen\Resource<Festival> */
class FestivalResource extends Resource
{
    /** @var list<string> What the repeater's hooks saw. */
    public static array $log = [];

    protected string $model = Festival::class;

    public function recordTitle(Columns $festival): Column
    {
        return $festival->title;
    }

    public function form(Columns $festival): Form
    {
        return Form::make([
            TextInput::make($festival->title)->required(),
            RichEditor::make($festival->programme)
                ->toolbarButtons([[Tool::Bold, Tool::Link, Tool::AttachFiles, Tool::CustomBlocks]])
                ->fileAttachmentsDisk('local')->fileAttachmentsDirectory('programmes')
                ->customBlocks(BandCard::class)
                ->mentions(Band::class, fn (Columns $band) => $band->name),
            MarkdownEditor::make($festival->notes)->toolbarButtons([[MarkdownEditorTool::Bold, MarkdownEditorTool::AttachFiles]])->fileAttachmentsDisk('public')->fileAttachmentsDirectory('notes'),
            Repeater::make($festival->speakers, Speaker::class, fn (Columns $speaker): array => [
                TextInput::make($speaker->name)->required()->afterStateUpdated(fn (FormState $state): FormState => $state
                    ->set($speaker->topic, "{$state->get($speaker->name)}'s talk")),
                TextInput::make($speaker->topic),
                TextInput::make($speaker->minutes)->integer()->minValue(5)->maxValue(120),
                Toggle::make($speaker->keynote)->distinct(),
                TextInput::make($speaker->email)->email()->distinct()->requiredIfAccepted($speaker->keynote),
                FileUpload::make($speaker->photo)->disk('local')->directory('speakers')->image()->storeFileNamesIn($speaker->photo_name),
            ])->maxItems(4)->maxItemsForProcessing(10),
            Builder::make($festival->sections)->blocks([
                BuilderBlock::make('heading', Heading::class, fn (Columns $heading): array => [TextInput::make($heading->content)->required()]),
                BuilderBlock::make('story', Story::class, fn (Columns $story): array => [
                    Select::records($story->band_id, Band::class, fn (Columns $band) => $band->name)->searchable()->createOptionForm()->editOptionForm(),
                    TextInput::make($story->title)->required(),
                ])->maxItems(1),
            ]),
            Repeater::make($festival->contracts, Contract::class, fn (Columns $contract): array => [
                TextInput::make($contract->party)->required(),
                TextInput::make($contract->fee)->integer()->visibleFor('negotiate'),
            ]),
            Repeater::hasMany($festival->slots, fn (Columns $slot): array => [
                TextInput::make($slot->title)->required()->afterStateUpdated(fn (FormState $state): FormState => $state->set($slot->minutes, strlen((string) $state->get($slot->title)))),
                TextInput::make($slot->minutes)->integer()->default(30),
                TextInput::make($slot->room)->editableFor('assignRoom'),
                TextInput::make($slot->pin),
                FileUpload::make($slot->poster)->disk('local')->directory('posters')->image(),
                Repeater::hasMany($slot->cues, fn (Columns $cue): array => [TextInput::make($cue->name)->required(), TextInput::make($cue->pin)]),
            ])->orderColumn(fn (Columns $slot) => $slot->position)
                ->afterCreate(self::log('created'))->afterSave(self::log('saved'))->beforeDelete(self::log('deleting'))->afterDelete(self::log('deleted'))
                ->liveDebounced(300)
                ->afterStateUpdated(fn (FormState $state): FormState => $state->set($festival->minutes, $state->items($festival->slots)->sum(fn (Slot $slot): int => $slot->minutes ?? 0))),
            TextInput::make($festival->minutes)->integer()->readOnly(),
            Repeater::belongsToMany($festival->bands->name, Appearance::class, fn (Columns $appearance): array => [
                TextInput::make($appearance->fee)->integer()->required()->minValue(0),
                TextInput::make($appearance->pass),
            ]),
        ]);
    }

    public function infolist(Columns $festival): Infolist
    {
        return Infolist::make([
            TextEntry::make($festival->programme)->html()->customBlocks(BandCard::class)->fileAttachmentsDisk('local')->placeholder('Not written yet'),
            TextEntry::make($festival->notes)->markdown(),
        ]);
    }

    public function table(Columns $festival): Table
    {
        return Table::make([TextColumn::make($festival->title)])->recordActions([ReplicateAction::make(), DeleteAction::make(), Announce::class]);
    }

    /** @return Closure(Slot): void */
    private static function log(string $what): Closure
    {
        return function (Slot $slot) use ($what): void {
            self::$log[] = "{$what} {$slot->title}";
        };
    }
}
