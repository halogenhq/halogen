<?php

declare(strict_types=1);

namespace App\Mail;

use App\Models\User;
use Halogen\Documents\KeptDocument;
use Illuminate\Bus\Queueable;
use Illuminate\Mail\Mailable;
use Illuminate\Mail\Mailables\Content;
use Illuminate\Mail\Mailables\Envelope;
use Illuminate\Queue\SerializesModels;

final class FeeStatementMail extends Mailable
{
    use Queueable, SerializesModels;

    public function __construct(public User $writer, public KeptDocument $file) {}

    public function envelope(): Envelope
    {
        return new Envelope(subject: __('Your fee statement'));
    }

    public function content(): Content
    {
        return new Content(htmlString: nl2br(e(__("Hi :name,\n\nYour fee statement is attached.", ['name' => $this->writer->name]))));
    }

    /** @return list<KeptDocument> */
    public function attachments(): array
    {
        return [$this->file];
    }
}
