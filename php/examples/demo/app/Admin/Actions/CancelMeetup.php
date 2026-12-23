<?php

declare(strict_types=1);

namespace App\Admin\Actions;

use App\Models\Meetup;
use Halogen\Action\Action;
use Halogen\Action\ActionResult;
use Halogen\Action\Definition;
use Halogen\Action\Input;
use Halogen\Eloquent\Columns;
use Halogen\Form\Textarea;
use Halogen\Notification;
use Halogen\Schema\Color;
use Halogen\Schema\Status;
use Illuminate\Database\Eloquent\Model;

/** @extends Action<Meetup, CancelMeetupInput> */
final class CancelMeetup extends Action
{
    protected string $model = Meetup::class;

    public function ability(): string
    {
        return 'update';
    }

    public function definition(Definition $action): Definition
    {
        return $action
            ->label(__('Cancel meetup'))
            ->pastLabel(__('Cancelled the meetup'))
            ->color(Color::Danger)
            ->slideOver()
            ->modalDescriptionUsing(fn (Meetup $meetup): string => __('“:title” comes off the calendar.', ['title' => $meetup->title]))
            ->schema(CancelMeetupInput::class, fn (Columns $input): array => [
                Textarea::make($input->reason)->helperText(__('The event page tells the registrants.'))->required()->maxLength(500)->rows(4),
            ])
            ->modalSubmitActionLabel(__('Cancel meetup'))
            ->visibleUsing(fn (Meetup $meetup): bool => $meetup->cancelled_at === null && $meetup->starts_at->isFuture());
    }

    public function handle(Model $record, Input $input): ActionResult
    {
        $record->forceFill(['cancelled_at' => now(), 'cancellation_reason' => $input->reason])->save();

        return ActionResult::notify(Notification::make(__('Meetup cancelled.'))->body($record->title)->status(Status::Success));
    }
}
