<?php

declare(strict_types=1);

namespace App\Mail;

use App\Models\Order;
use Illuminate\Mail\Mailable;
use Illuminate\Mail\Mailables\Content;

final class OrderToShip extends Mailable
{
    public function __construct(private readonly Order $order) {}

    // #region resources/labels-and-urls/linking-4
    public function content(): Content
    {
        // Open the shipping action for this order.
        $url = route('halogen.admin.orders.index', ['action' => 'mark-as-shipped', 'record' => $this->order]);

        return new Content(htmlString: '<a href="'.e($url).'">Ship the order</a>');
    }
    // #endregion resources/labels-and-urls/linking-4
}
