<?php

declare(strict_types=1);

namespace Halogen\Tests\Fixtures\Festival;

use Halogen\Action\ReplicateAction;
use Halogen\Api\ApiAccess;
use Halogen\Eloquent\Column;
use Halogen\Eloquent\Columns;
use Halogen\Form\Fieldset;
use Halogen\Form\FileUpload;
use Halogen\Form\Form;
use Halogen\Form\FormState;
use Halogen\Form\Group;
use Halogen\Form\Repeater;
use Halogen\Form\Select;
use Halogen\Form\TextInput;
use Halogen\Resource;
use Halogen\Table\Table;
use Halogen\Table\TextColumn;

use function Halogen\Form\field;

/** @extends \Halogen\Resource<Gig> */
class GigResource extends Resource
{
    protected string $model = Gig::class;

    public function recordTitle(Columns $gig): Column
    {
        return $gig->title;
    }

    public function form(Columns $gig): Form
    {
        return Form::make([
            TextInput::make($gig->title)->required(),
            Group::belongsTo($gig->hall, fn (Columns $hall): array => [
                TextInput::make($hall->name)->required()->afterStateUpdated(fn (FormState $state): FormState => $state
                    ->set($hall->email, mb_strtolower((string) $state->get($hall->name)).'@halls.test')
                    ->set($gig->title, "{$state->get($gig->title)} at {$state->get($hall->name)}")),
                TextInput::make($hall->email)->email()->required()->unique(),
                TextInput::make($hall->door_code)->visibleFor('open'),
                Select::records($hall->band_id, Band::class, fn (Columns $band) => $band->name)->searchable()->nullable()->createOptionForm()->editOptionForm(),
                FileUpload::make($hall->plan)->disk('local')->directory('plans')->image()->openable(),
            ]),
            Fieldset::belongsTo($gig->promoter, fn (Columns $promoter): array => [TextInput::make($promoter->name)->required()]),
            Fieldset::hasOne($gig->rider, fn (Columns $rider): array => [
                TextInput::make($rider->contact)->required(),
                Repeater::make($rider->needs, Cable::class, fn (Columns $cable): array => [TextInput::make($cable->name)->required()]),
            ])->label('Technical rider')->hiddenWhen(field($gig->title)->contains('acoustic')),
        ]);
    }

    public function table(Columns $gig): Table
    {
        return Table::make([TextColumn::make($gig->title)])->recordActions([ReplicateAction::make()]);
    }

    public function api(Columns $gig): ApiAccess
    {
        return ApiAccess::read();
    }
}
