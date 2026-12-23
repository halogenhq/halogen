<?php

declare(strict_types=1);

namespace Halogen\Tests\Fixtures\Radio;

use Illuminate\Broadcasting\PrivateChannel;
use Illuminate\Contracts\Broadcasting\ShouldBroadcast;

/** The shop's own event. */
final class ParcelPlaced implements ShouldBroadcast
{
    public function __construct(public string $publication, public int $parcel) {}

    public function broadcastOn(): PrivateChannel
    {
        return new PrivateChannel("parcels.{$this->publication}");
    }

    public function broadcastAs(): string
    {
        return 'parcel.placed';
    }
}
