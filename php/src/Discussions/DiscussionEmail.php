<?php

declare(strict_types=1);

namespace Halogen\Discussions;

use Halogen\Http\Catalog;
use Illuminate\Mail\Mailable;
use Illuminate\Mail\Mailables\Content;
use Illuminate\Mail\Mailables\Envelope;

/** Who mentioned the user or replied, the start of the message, and the page that they read the discussion on. */
final class DiscussionEmail extends Mailable
{
    public $markdown = 'halogen::mail.discussion';

    public $textView = 'halogen::mail.text.discussion';

    public function __construct(public readonly string $title, public readonly string $excerpt, public readonly string $url, public readonly ?string $profileUrl = null) {}

    public function envelope(): Envelope
    {
        return new Envelope(subject: $this->title);
    }

    public function content(): Content
    {
        $catalog = Catalog::current();

        return new Content(with: [
            'action' => $catalog->message('discussions.notifications.open'),
            'reason' => $catalog->message('mail.discussion.reason', ['app' => config()->string('app.name')]),
            'turnOff' => $catalog->message('mail.discussion.turn_off'),
            'hint' => $catalog->message('mail.link'),
        ]);
    }
}
