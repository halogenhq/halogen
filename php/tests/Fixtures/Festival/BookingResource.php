<?php

declare(strict_types=1);

namespace Halogen\Tests\Fixtures\Festival;

use Halogen\Ai\AiAccess;
use Halogen\Eloquent\Column;
use Halogen\Eloquent\Columns;
use Halogen\Form\CustomField;
use Halogen\Form\Form;
use Halogen\Form\Repeater;
use Halogen\Form\Select;
use Halogen\Form\TextInput;
use Halogen\Resource;
use Halogen\Table\Table;
use Halogen\Table\TextColumn;

/** @extends \Halogen\Resource<Festival> */
final class BookingResource extends Resource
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
            Repeater::make($festival->contracts, Deal::class, fn (Columns $deal): array => [
                TextInput::make($deal->party)->required(),
                TextInput::make($deal->pin)->label('PIN')->password(),
                Repeater::make($deal->guests, Guest::class, fn (Columns $guest): array => [
                    TextInput::make($guest->name)->required(),
                    TextInput::make($guest->code)->password(),
                ]),
            ]),
            Select::belongsToMany($festival->bands->name),
            CustomField::related($festival->input('allowance'), new Allowance, 'AllowanceInput'),
            Repeater::hasMany($festival->slots, fn (Columns $slot): array => [
                TextInput::make($slot->title)->required(),
                Repeater::hasMany($slot->cues, fn (Columns $cue): array => [TextInput::make($cue->name)->required()]),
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
}
