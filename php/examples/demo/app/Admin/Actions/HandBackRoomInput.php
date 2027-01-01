<?php

declare(strict_types=1);

namespace App\Admin\Actions;

use Halogen\Action\Input;
use Halogen\Signature\NewSignature;

final readonly class HandBackRoomInput implements Input
{
    public function __construct(public NewSignature $room_return) {}
}
