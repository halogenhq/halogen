<?php

declare(strict_types=1);

namespace App\Mail;

use App\Models\Order;
use Illuminate\Bus\Queueable;
use Illuminate\Mail\Mailable;
use Illuminate\Mail\Mailables\Content;
use Illuminate\Mail\Mailables\Envelope;
use Illuminate\Queue\SerializesModels;

final class OrderConfirmation extends Mailable
{
    use Queueable;
    use SerializesModels;

    public function __construct(private readonly Order $order) {}

    public function envelope(): Envelope
    {
        return new Envelope(subject: "Your order #{$this->order->number}");
    }

    public function content(): Content
    {
        return new Content(htmlString: 'Thanks for your order.');
    }
}
