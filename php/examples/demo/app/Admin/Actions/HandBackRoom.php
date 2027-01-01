<?php

declare(strict_types=1);

namespace App\Admin\Actions;

use App\Admin\RoomReturn;
use App\Models\Meetup;
use Halogen\Action\Action;
use Halogen\Action\ActionResult;
use Halogen\Action\Definition;
use Halogen\Eloquent\Columns;
use Halogen\Schema\Icon;

/**
 * Hands the room back once the evening is over: the organiser passes the tablet to the venue's caretaker, who signs that it
 * was returned in good order.
 *
 * @extends Action<Meetup, HandBackRoomInput>
 */
final class HandBackRoom extends Action
{
    public function ability(): string
    {
        return 'handBackRoom';
    }

    public function definition(Definition $action): Definition
    {
        return $action
            ->label(__('Hand back the room'))
            ->pastLabel(__('Handed back the room'))
            ->icon(Icon::Signature)
            ->visibleUsing(fn (Meetup $meetup): bool => $meetup->hasUsedItsRoom())
            ->schema(HandBackRoomInput::class, fn (Columns $input): array => [
                RoomReturn::signature()->input($input->room_return)->required(),
            ]);
    }

    public function handle(Meetup $meetup, HandBackRoomInput $input): ActionResult
    {
        RoomReturn::signature()->sign($meetup, $input->room_return);

        return ActionResult::success(__('Room handed back'));
    }
}
