<?php

declare(strict_types=1);

namespace App\Admin;

use Halogen\Signature\Signature;

/** The venue's caretaker signs on the organiser's tablet that the room was returned in good order. */
final class RoomReturn
{
    public static function signature(): Signature
    {
        return Signature::make('room_return')
            ->label(__('Room accepted by'))
            ->statement(__('The room was returned in good order.'))
            ->clearableFor('clearRoomReturn');
    }
}
