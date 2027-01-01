<?php

declare(strict_types=1);

namespace Halogen\Documents\Tests;

use Halogen\Documents\KeptDocument;
use Illuminate\Bus\Queueable;
use Illuminate\Mail\Mailable;
use Illuminate\Mail\Mailables\Content;
use Illuminate\Mail\Mailables\Envelope;
use Illuminate\Queue\SerializesModels;

final class InvoiceMail extends Mailable
{
    use Queueable, SerializesModels;

    public function __construct(public Order $order, public KeptDocument $file) {}

    public function envelope(): Envelope
    {
        return new Envelope(subject: "Invoice {$this->order->number}");
    }

    public function content(): Content
    {
        return new Content(htmlString: '<p>It is attached.</p>');
    }

    /** @return list<KeptDocument> */
    public function attachments(): array
    {
        return [$this->file];
    }
}
