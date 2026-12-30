<?php

declare(strict_types=1);

namespace Halogen\Tests\Fixtures\Festival;

use Halogen\Ai\AiAccess;
use Halogen\Api\ApiAccess;
use Halogen\Eloquent\Column;
use Halogen\Eloquent\Columns;
use Halogen\Form\Builder;
use Halogen\Form\BuilderBlock;
use Halogen\Form\FileUpload;
use Halogen\Form\Form;
use Halogen\Form\Repeater;
use Halogen\Form\TextInput;
use Halogen\Resource;
use Halogen\Table\Table;
use Halogen\Table\TextColumn;

/**
 * Its lists hold private files and public ones.
 *
 * @extends \Halogen\Resource<Festival>
 */
final class RosterResource extends Resource
{
    protected string $model = Festival::class;

    public function recordTitle(Columns $festival): Column
    {
        return $festival->title;
    }

    public function form(Columns $festival): Form
    {
        return Form::make([
            TextInput::make($festival->title)->required(),
            Repeater::make($festival->speakers, Speaker::class, fn (Columns $speaker): array => [
                TextInput::make($speaker->name)->required(),
                FileUpload::make($speaker->photo)->disk('local')->directory('speakers')->image()->storeFileNamesIn($speaker->photo_name),
            ]),
            Builder::make($festival->sections)->blocks([
                BuilderBlock::make('portrait', Speaker::class, fn (Columns $speaker): array => [
                    TextInput::make($speaker->name)->required(),
                    FileUpload::make($speaker->photo)->disk('public')->directory('portraits')->image(),
                ]),
            ]),
            Repeater::hasMany($festival->slots, fn (Columns $slot): array => [
                TextInput::make($slot->title)->required(),
                FileUpload::make($slot->poster)->disk('local')->directory('posters')->image(),
            ]),
        ]);
    }

    public function table(Columns $festival): Table
    {
        return Table::make([TextColumn::make($festival->title)]);
    }

    public function ai(Columns $festival): AiAccess
    {
        return AiAccess::read()->create()->update();
    }

    public function api(Columns $festival): ApiAccess
    {
        return ApiAccess::read()->create()->update();
    }
}
