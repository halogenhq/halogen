<?php

declare(strict_types=1);

namespace Docs\Actions;

use App\Models\Order;
use Illuminate\Contracts\Queue\ShouldQueue;
use Illuminate\Foundation\Queue\Queueable;
use Illuminate\Support\Facades\Http;

final class RequestPickup implements ShouldQueue
{
    use Queueable;

    public function __construct(public readonly Order $order) {}

    public function handle(): void
    {
        $reference = Http::post('https://carrier.example/pickups', ['order' => $this->order->number])->throw()->body();
        $this->order->forceFill(['notes' => "Pickup {$reference}"])->save();
    }
}
