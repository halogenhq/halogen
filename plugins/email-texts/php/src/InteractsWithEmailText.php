<?php

declare(strict_types=1);

namespace Halogen\EmailTexts;

use Illuminate\Database\Eloquent\Model;
use Illuminate\Mail\Mailables\Content;
use Illuminate\Mail\Mailables\Envelope;

/**
 * Gives a mailable its subject and its body, in the language that Laravel sends it in.
 *
 * @phpstan-require-implements HasEmailText
 */
trait InteractsWithEmailText
{
    public function envelope(): Envelope
    {
        return new Envelope(subject: app(Composer::class)->subject($this));
    }

    public function content(): Content
    {
        return app(Composer::class)->content($this);
    }

    public function emailTextTenant(): Model|int|string|null
    {
        return null;
    }
}
