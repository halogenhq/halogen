<?php

declare(strict_types=1);

namespace App\Admin\Actions;

use App\Admin\MeetupResource;
use App\Models\Meetup;
use App\Models\Venue;
use Halogen\Action\Action;
use Halogen\Action\ActionResult;
use Halogen\Action\Definition;
use Halogen\Action\Input;
use Halogen\Eloquent\Columns;
use Halogen\Form\DateTimePicker;
use Halogen\Form\Step;
use Halogen\Form\TextInput;
use Halogen\Form\ToggleButtons;
use Halogen\Form\Wizard;
use Illuminate\Database\Eloquent\Model;

/**
 * Plans a meetup at the venue that an organiser is reading about: what the night is, then when it runs. It takes the
 * venue's capacity and opens on its edit page, where the organiser fills in the rest.
 *
 * @extends Action<Venue, ScheduleMeetupInput>
 */
final class ScheduleMeetup extends Action
{
    protected string $model = Venue::class;

    // Meetups run on Hanoi time, whatever the organiser's own zone.
    private const string TIMEZONE = 'Asia/Ho_Chi_Minh';

    public function ability(): string
    {
        return 'scheduleMeetup';
    }

    public function definition(Definition $action): Definition
    {
        return $action
            ->label(__('Schedule a meetup'))
            ->pastLabel(__('Scheduled a meetup'))
            ->schema(ScheduleMeetupInput::class, fn (Columns $input): array => [
                Wizard::make([
                    Step::make(__('Event'))->key('event')->schema([
                        TextInput::make($input->title)->required()->maxLength(255),
                        ToggleButtons::enum($input->kind)->required()->grouped(),
                    ]),
                    Step::make(__('Time'))->key('time')->schema([
                        DateTimePicker::make($input->starts_at)->required()->timezone(self::TIMEZONE),
                        DateTimePicker::make($input->ends_at)->timezone(self::TIMEZONE)->after($input->starts_at),
                    ]),
                ]),
            ])
            ->modalSubmitActionLabel(__('Schedule meetup'));
    }

    public function handle(Model $record, Input $input): ActionResult
    {
        $meetup = (new Meetup)->forceFill([
            'venue_id' => $record->id,
            'title' => $input->title,
            'kind' => $input->kind,
            'starts_at' => $input->starts_at,
            'ends_at' => $input->ends_at,
            'capacity' => $record->capacity,
        ]);
        $meetup->save();

        return ActionResult::success(__('Meetup scheduled.'))->redirect(MeetupResource::editUrl($meetup));
    }
}
